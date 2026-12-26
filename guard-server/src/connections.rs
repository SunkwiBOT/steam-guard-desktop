use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, Once, PoisonError};
use std::time::Duration;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::serve::Listener;
use axum::Router;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::Request;
use hyper_util::rt::{TokioIo, TokioTimer};
use steam_kit::logging;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tower_service::Service;

use crate::attempts::client_of;

// ! For the headers of the next request, so a connection left idle is closed too.
const HEADERS_TIMEOUT: Duration = Duration::from_secs(30);
// ! Far above what browsers open, even all behind the one address of a proxy; below the 1024
// files a process may usually hold.
const MAX_CONNECTIONS: usize = 512;
pub(crate) const MAX_CONNECTIONS_PER_CLIENT: usize = 128;

static FULL_ONCE: Once = Once::new();

#[derive(Default)]
struct Connections(Mutex<HashMap<IpAddr, usize>>);

// ! Every request carries its connection's place: a websocket keeps it, as its connection ends
// for the HTTP server once upgraded.
pub(crate) struct Place {
    connections: Arc<Connections>,
    client: IpAddr,
}

impl Connections {
    fn take(self: &Arc<Self>, address: IpAddr) -> Option<Place> {
        let client = client_of(address);
        let mut open = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let held = open.get(&client).copied().unwrap_or_default();

        if held >= MAX_CONNECTIONS_PER_CLIENT || open.values().sum::<usize>() >= MAX_CONNECTIONS {
            return None;
        }

        open.insert(client, held + 1);

        Some(Place {
            connections: self.clone(),
            client,
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut open = self
            .connections
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        if let Some(held) = open.get_mut(&self.client) {
            *held -= 1;

            if *held == 0 {
                open.remove(&self.client);
            }
        }
    }
}

// ! `axum::serve` limits neither how long a client takes
// to send its headers nor how many connections it opens.
pub async fn serve(mut listener: TcpListener, app: Router, stopping: CancellationToken) {
    let connections = Arc::new(Connections::default());
    let tasks = TaskTracker::new();
    let mut http = http1::Builder::new();

    http.timer(TokioTimer::new())
        .header_read_timeout(HEADERS_TIMEOUT);

    loop {
        let (stream, peer) = tokio::select! {
            () = stopping.cancelled() => break,
            accepted = Listener::accept(&mut listener) => accepted,
        };
        let Some(place) = connections.take(peer.ip()) else {
            FULL_ONCE.call_once(|| {
                logging::write(&format!(
                    "server: refused a connection from {}, too many are open",
                    peer.ip().to_canonical()
                ));
            });

            continue;
        };
        let place = Arc::new(place);
        let app = app.clone();
        let service = service_fn(move |mut request: Request<Incoming>| {
            request.extensions_mut().insert(ConnectInfo(peer));
            request.extensions_mut().insert(place.clone());

            app.clone().call(request.map(Body::new))
        });
        let connection = http
            .serve_connection(TokioIo::new(stream), service)
            .with_upgrades();
        let stopping = stopping.clone();

        tasks.spawn(async move {
            tokio::pin!(connection);

            // ! A connection that fails concerns its client only.
            tokio::select! {
                _ = connection.as_mut() => return,
                () = stopping.cancelled() => connection.as_mut().graceful_shutdown(),
            }

            let _ = connection.await;
        });
    }

    drop(listener);
    tasks.close();
    tasks.wait().await;
}
