use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use axum::Extension;
use tokio::sync::broadcast;
use tokio::time::{interval_at, Instant, MissedTickBehavior};

use super::{AppState, Failure, ServerErrorCode};
use crate::access::from_own_page;
use crate::connections::Place;
use crate::host::CommandHost;
use crate::sessions::Lease;

// ! A proxy closes a silent connection (nginx after 60 s), and one that died halfway would stay
// open: a ping left unanswered ends it.
const PING_INTERVAL: Duration = Duration::from_secs(30);
const SEND_TIMEOUT: Duration = Duration::from_secs(10);
// ! A page only answers pings.
const INCOMING_MAX_BYTES: usize = 4 * 1024;

// ! A websocket and not server-sent events: Home Assistant's ingress compresses a stream of text
// and holds its first events back until the compressor's buffer is full.
pub async fn events<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    Extension(lease): Extension<Lease>,
    Extension(place): Extension<Arc<Place>>,
    headers: HeaderMap,
    upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Result<Response, Failure> {
    // ! The browser opens a websocket to another site without asking that site first.
    if !from_own_page(&headers) {
        return Err(ServerErrorCode::CrossSiteRequest.into());
    }

    let upgrade = upgrade.map_err(|_| ServerErrorCode::InvalidRequest)?;
    let events = state.events.subscribe();

    Ok(upgrade
        .max_message_size(INCOMING_MAX_BYTES)
        .max_frame_size(INCOMING_MAX_BYTES)
        .on_upgrade(move |socket| async move {
            push(socket, events, lease).await;
            drop(place);
        }))
}

async fn send(socket: &mut WebSocket, message: Message) -> bool {
    matches!(
        tokio::time::timeout(SEND_TIMEOUT, socket.send(message)).await,
        Ok(Ok(()))
    )
}

async fn push(mut socket: WebSocket, mut events: broadcast::Receiver<Utf8Bytes>, lease: Lease) {
    let ended = lease.ended();
    tokio::pin!(ended);

    let mut ping = interval_at(Instant::now() + PING_INTERVAL, PING_INTERVAL);
    ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut answered = true;

    loop {
        tokio::select! {
            // ! Once the session has ended, not one more event goes out.
            biased;

            () = &mut ended => {
                send(&mut socket, Message::Close(None)).await;

                return;
            }
            event = events.recv() => match event {
                Ok(text) => {
                    if !send(&mut socket, Message::Text(text)).await {
                        return;
                    }
                }
                Err(_) => return,
            },
            _ = ping.tick() => {
                if !answered || !send(&mut socket, Message::Ping(Default::default())).await {
                    return;
                }

                answered = false;
            }
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                Some(Ok(_)) => answered = true,
            },
        }
    }
}
