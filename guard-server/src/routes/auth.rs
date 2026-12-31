use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Once};
use std::time::Duration;

use axum::extract::rejection::JsonRejection;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use guard_core::error_code::ErrorCode;
use serde::{Deserialize, Serialize};
use steam_kit::logging;
use steam_kit::secret::Secret;
use ts_rs::TS;

use super::{AppState, Failure, ServerErrorCode, API_PREFIX};
use crate::access::{allows_write, cookie_session, Visitor};
use crate::attempts::{News, SignIn, LOCKOUT};
use crate::host::CommandHost;
use crate::sessions::{Lease, SESSION_MAX_AGE};

const WRONG_PASSWORD_DELAY: Duration = Duration::from_millis(500);
const HOST_REFUSED: &str = "This server does not answer at this address. Add its name to SGD_ALLOWED_HOSTS, then restart the server.\n";

static HOST_REFUSED_ONCE: Once = Once::new();
static CROSS_SITE_ONCE: Once = Once::new();

pub async fn admit<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    mut request: Request,
    next: Next,
) -> Response {
    let Ok(visitor) = state.access.admit(request.headers(), peer.ip()) else {
        HOST_REFUSED_ONCE.call_once(|| {
            logging::write(
                "server: refused a request for a host name that SGD_ALLOWED_HOSTS does not list",
            );
        });

        return if request.uri().path().starts_with(API_PREFIX) {
            Failure::from(ServerErrorCode::HostNotAllowed).into_response()
        } else {
            (StatusCode::FORBIDDEN, HOST_REFUSED).into_response()
        };
    };

    if !allows_write(request.method(), request.headers()) {
        CROSS_SITE_ONCE.call_once(|| {
            logging::write("server: refused a request sent by a page of another site");
        });

        return Failure::from(ServerErrorCode::CrossSiteRequest).into_response();
    }

    request.extensions_mut().insert(visitor);
    next.run(request).await
}

fn lease<H>(state: &AppState<H>, visitor: Visitor, headers: &HeaderMap) -> Option<Lease> {
    if let Some(session) = visitor.ingress_session {
        return Some(state.sessions.through_ingress(session));
    }

    state.sessions.find(cookie_session(headers)?)
}

// ! Runs before the body is read: an anonymous request is never parsed.
pub async fn require_session<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    Extension(visitor): Extension<Visitor>,
    mut request: Request,
    next: Next,
) -> Response {
    let Some(lease) = lease(&state, visitor, request.headers()) else {
        return Failure::from(ServerErrorCode::Unauthorized).into_response();
    };

    request.extensions_mut().insert(lease);
    next.run(request).await
}

#[derive(Serialize, TS)]
#[ts(export_to = "SessionResponse.ts")]
pub struct SessionResponse {
    pub session: SessionState,
}

#[derive(Serialize, TS)]
#[ts(export_to = "SessionState.ts")]
pub struct SessionState {
    pub signed_in: bool,
    pub can_sign_out: bool,
    // ! After a restart the server's answers no longer follow the ones
    // the page holds, and the page itself may be an older version.
    pub server_run: String,
}

pub async fn session<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    Extension(visitor): Extension<Visitor>,
    headers: HeaderMap,
) -> Json<SessionResponse> {
    let signed_in = lease(&state, visitor, &headers).is_some();

    Json(SessionResponse {
        session: SessionState {
            signed_in,
            can_sign_out: signed_in && visitor.ingress_session.is_none(),
            server_run: state.sessions.run().to_owned(),
        },
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    password: Secret,
}

fn log_refusal(news: &News, address: IpAddr) {
    let address = address.to_canonical();

    logging::write(&match news {
        News::FirstFailure => format!("server: wrong server password from {address}"),
        News::FirstLockout => format!(
            "server: too many wrong server passwords from {address}, refused for {} seconds each time",
            LOCKOUT.as_secs()
        ),
    });
}

pub fn open_session<H: CommandHost>(state: &Arc<AppState<H>>) -> String {
    let (cookie, lease) = state.sessions.create();
    let state = Arc::clone(state);

    tokio::spawn(async move {
        lease.ended().await;
        // ! First, so that an upload still running sees that its session is over.
        lease.revoke();

        let _ =
            tokio::task::spawn_blocking(move || state.host.forget_session(lease.session())).await;
    });

    cookie
}

pub async fn login<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    Extension(visitor): Extension<Visitor>,
    headers: HeaderMap,
    body: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Response, Failure> {
    let Json(LoginRequest { password }) = body.map_err(|_| ServerErrorCode::InvalidRequest)?;
    let turn = state.attempts.turn().await;
    let checked = Arc::clone(&state);
    // ! On a worker thread, which counts the attempt even when the visitor leaves before its end.
    let outcome = tokio::task::spawn_blocking(move || {
        let _turn = turn;

        checked
            .attempts
            .attempt(visitor.address, || checked.password.matches(&password))
    })
    .await
    .map_err(|_| ErrorCode::WorkerFailed)?;

    match outcome {
        SignIn::Accepted => {}
        SignIn::Refused { news } => {
            if let Some(news) = news {
                log_refusal(&news, visitor.address);
            }

            tokio::time::sleep(WRONG_PASSWORD_DELAY).await;

            return Err(ServerErrorCode::WrongServerPassword.into());
        }
        SignIn::LockedOut { retry_after } => return Err(Failure::locked_out(retry_after)),
    }

    if let Some(previous) = cookie_session(&headers) {
        state.sessions.revoke(previous);
    }

    let session = open_session(&state);
    let cookie = state
        .access
        .session_cookie(&session, SESSION_MAX_AGE, &headers, visitor.address);

    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

pub async fn logout<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    Extension(visitor): Extension<Visitor>,
    headers: HeaderMap,
) -> Response {
    if let Some(session) = cookie_session(&headers) {
        state.sessions.revoke(session);
    }

    let cleared = state
        .access
        .session_cookie("", Duration::ZERO, &headers, visitor.address);

    (StatusCode::NO_CONTENT, [(header::SET_COOKIE, cleared)]).into_response()
}
