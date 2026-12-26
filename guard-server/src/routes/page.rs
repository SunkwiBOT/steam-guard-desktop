use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, HeaderValue, Uri};
use axum::response::{IntoResponse, Response};

use super::{not_found, AppState};
use crate::host::CommandHost;
use crate::installation::Installation;

const PAGE: &str = "index.html";
const HEAD: &str = "<head>";
// ! Named after their content by the build.
const HASHED_FILES: &str = "assets/";
const IMMUTABLE: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");
const REVALIDATE: HeaderValue = HeaderValue::from_static("no-cache");

#[derive(rust_embed::Embed)]
#[folder = "$CARGO_MANIFEST_DIR/../ui/dist/"]
struct Interface;

pub async fn page<H: CommandHost>(State(state): State<Arc<AppState<H>>>, uri: Uri) -> Response {
    let path = match uri.path().trim_start_matches('/') {
        "" => PAGE,
        path => path,
    };
    let Some(file) = Interface::get(path) else {
        return not_found().await.into_response();
    };

    if path == PAGE {
        let Ok(html) = std::str::from_utf8(&file.data) else {
            return not_found().await.into_response();
        };

        return (
            [
                (
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                ),
                (header::CACHE_CONTROL, REVALIDATE),
            ],
            with_installation(html, state.installation),
        )
            .into_response();
    }

    let content_type = mime_guess::from_path(path).first_or_octet_stream();
    let cache_control = if path.starts_with(HASHED_FILES) {
        IMMUTABLE
    } else {
        REVALIDATE
    };

    (
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_str(content_type.as_ref())
                    .expect("a known content type is plain ASCII"),
            ),
            (header::CACHE_CONTROL, cache_control),
        ],
        file.data,
    )
        .into_response()
}

// ! Read by the interface (`ui/src/shared/api/host.ts`) before its first request.
fn with_installation(html: &str, installation: Installation) -> String {
    let meta = format!(
        "{HEAD}<meta name=\"server-installation\" content=\"{}\" />",
        installation.page_value()
    );

    html.replacen(HEAD, &meta, 1)
}
