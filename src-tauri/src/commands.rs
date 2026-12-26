use guard_app::GuardApp;
use guard_core::error_code::ErrorCode;
use steam_kit::desktop::tray;
use tauri::{AppHandle, State};

pub mod clipboard;
pub mod logs;
pub mod preferences;
pub mod snapshots;
pub mod updates;

pub(crate) async fn on_worker<T: Send + 'static>(
    guard: State<'_, GuardApp>,
    operation: impl FnOnce(&GuardApp) -> Result<T, ErrorCode> + Send + 'static,
) -> Result<T, ErrorCode> {
    let guard = guard.inner().clone();

    tauri::async_runtime::spawn_blocking(move || operation(&guard))
        .await
        .unwrap_or(Err(ErrorCode::WorkerFailed))
}

pub(crate) async fn on_worker_then_tray<T: Send + 'static>(
    app: &AppHandle,
    guard: State<'_, GuardApp>,
    operation: impl FnOnce(&GuardApp) -> Result<T, ErrorCode> + Send + 'static,
) -> Result<T, ErrorCode> {
    // ! A step that fails may still have changed the accounts: a link Steam had already accepted is saved.
    let result = on_worker(guard, operation).await;
    tray::refresh_menu(app);

    result
}
