mod auth;
mod channel;
mod commands;
mod failure;
mod page;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{ConnectInfo, DefaultBodyLimit, Request, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::middleware::{from_fn_with_state, Next};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use tower_http::compression::CompressionLayer;
use tower_http::timeout::{RequestBodyDeadlineLayer, RequestBodyTimeoutLayer};

use crate::access::Access;
use crate::attempts::{SignInAttempts, VaultFailures};
use crate::events::Events;
use crate::host::CommandHost;
use crate::installation::Installation;
use crate::password::Password;
use crate::sessions::Sessions;

pub use auth::{SessionResponse, SessionState};
pub use failure::{Failure, ServerErrorCode};

pub const HEALTH: &str = "/api/health";
const SESSION: &str = "/api/session";
const LOGIN: &str = "/api/login";
const LOGOUT: &str = "/api/logout";
const COMMAND: &str = "/api/command/{name}";
const EVENTS: &str = "/api/events";
const UPLOAD: &str = "/api/upload";
const EXPORT: &str = "/api/export";
const API_PREFIX: &str = "/api/";

const BODY_LIMIT_BYTES: usize = 64 * 1024;
// ! A file over its own limit is read to its end: a browser cut off in
// the middle of its upload shows a lost connection instead of the reason.
const UPLOAD_BODY_LIMIT_BYTES: usize = 64 * 1024 * 1024;

// ! A slow client holds a connection others may need, but a phone may lose its
// network for a moment, and the largest backup must pass at 20 kB a second.
const BODY_SILENCE: Duration = Duration::from_secs(30);
const BODY_TIME: Duration = Duration::from_secs(30);
const UPLOAD_BODY_TIME: Duration = Duration::from_secs(15 * 60);

// ! The desktop window's policy without its `connect-src`, read by `build.rs`.
const CONTENT_SECURITY_POLICY: &str = env!("PAGE_CSP");
const PERMISSIONS_POLICY: &str = "camera=(), microphone=(), geolocation=(), payment=(), usb=()";

pub struct AppState<H> {
    pub host: H,
    pub events: Events,
    pub access: Access,
    pub password: Password,
    pub installation: Installation,
    pub sessions: Sessions,
    pub attempts: SignInAttempts,
    pub vault_failures: VaultFailures,
}

pub fn router<H: CommandHost>(state: Arc<AppState<H>>) -> Router {
    let body_time = RequestBodyDeadlineLayer::new(BODY_TIME);
    let signed_in = Router::new()
        .route(
            COMMAND,
            post(commands::command::<H>).layer(body_time.clone()),
        )
        .route(
            UPLOAD,
            post(commands::upload::<H>).layer((
                RequestBodyDeadlineLayer::new(UPLOAD_BODY_TIME),
                DefaultBodyLimit::max(UPLOAD_BODY_LIMIT_BYTES),
            )),
        )
        .route(EXPORT, post(commands::export::<H>).layer(body_time.clone()))
        .route(EVENTS, get(channel::events::<H>))
        .route_layer(from_fn_with_state(
            state.clone(),
            auth::require_session::<H>,
        ));

    Router::new()
        .route(SESSION, get(auth::session::<H>))
        .route(LOGIN, post(auth::login::<H>).layer(body_time))
        .route(LOGOUT, post(auth::logout::<H>))
        .merge(signed_in)
        .method_not_allowed_fallback(not_found)
        .fallback(page::page::<H>)
        .layer(from_fn_with_state(state.clone(), auth::admit::<H>))
        // ! Outside the admission check: the container asks for it from inside.
        .route(HEALTH, get(health).fallback(not_found))
        .layer(DefaultBodyLimit::max(BODY_LIMIT_BYTES))
        .layer(RequestBodyTimeoutLayer::new(BODY_SILENCE))
        .layer(from_fn_with_state(state.clone(), response_headers::<H>))
        .layer(CompressionLayer::new())
        .with_state(state)
}

async fn health() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn not_found() -> Failure {
    ServerErrorCode::NotFound.into()
}

async fn response_headers<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let framed = state.access.through_ingress(peer.ip());
    let policy = content_security_policy(request.headers(), framed);
    let api = request.uri().path().starts_with(API_PREFIX);
    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    headers.insert(header::CONTENT_SECURITY_POLICY, policy);
    headers.insert(
        header::X_FRAME_OPTIONS,
        HeaderValue::from_static(if framed { "SAMEORIGIN" } else { "DENY" }),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static(PERMISSIONS_POLICY),
    );
    headers.insert(
        HeaderName::from_static("x-robots-tag"),
        HeaderValue::from_static("noindex, nofollow"),
    );

    if api {
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }

    response
}

// ! Ingress shows the page in a frame of Home Assistant's own origin; nothing else may frame it.
// The event channel's address is written out: not every browser takes `'self'` for a websocket.
fn content_security_policy(headers: &HeaderMap, framed: bool) -> HeaderValue {
    let ancestors = if framed { "'self'" } else { "'none'" };
    let channel = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .filter(|host| {
            host.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-:[]".contains(&byte))
        })
        .map(|host| format!(" ws://{host} wss://{host}"))
        .unwrap_or_default();

    HeaderValue::from_str(&format!(
        "{CONTENT_SECURITY_POLICY}; form-action 'self'; connect-src 'self'{channel}; frame-ancestors {ancestors}"
    ))
    .expect("the policy and a checked host are plain ASCII")
}
