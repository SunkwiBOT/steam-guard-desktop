use guard_core::error_code::ErrorCode;
use serde::Deserialize;
use steam_kit::desktop::links;
use steam_kit::desktop::release_notes::ReleaseNotes;
use steam_kit::logging;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export_to = "UrlDestination.ts", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum UrlDestination {
    ProjectPage,
}

impl UrlDestination {
    // ! Never an address given by the page.
    fn url(self) -> &'static str {
        match self {
            Self::ProjectPage => env!("CARGO_PKG_REPOSITORY"),
        }
    }
}

#[tauri::command(async)]
pub fn open_url(
    window: tauri::WebviewWindow,
    destination: UrlDestination,
) -> Result<(), ErrorCode> {
    let url = destination.url();
    logging::run("open_url", || Ok(links::open(&window, url)?))
}

#[tauri::command(async)]
pub fn open_release_link(
    window: tauri::WebviewWindow,
    release_notes: tauri::State<'_, ReleaseNotes>,
    url: String,
) -> Result<(), ErrorCode> {
    logging::run("open_release_link", || {
        Ok(links::open_release_link(&window, &release_notes, &url)?)
    })
}
