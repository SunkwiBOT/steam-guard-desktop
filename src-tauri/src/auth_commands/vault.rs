use guard_app::dto::SnapshotDto;
use guard_app::GuardApp;
use guard_core::error_code::ErrorCode;
use steam_kit::secret::Secret;
use tauri::{AppHandle, State};

use crate::commands::on_worker_then_tray;

#[tauri::command]
pub async fn authenticator_unlock(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    passphrase: Secret,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, |guard| guard.authenticator_unlock(passphrase)).await
}

#[tauri::command]
pub async fn authenticator_lock(
    app: AppHandle,
    guard: State<'_, GuardApp>,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, GuardApp::authenticator_lock).await
}

#[tauri::command]
pub async fn authenticator_set_passphrase(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    passphrase: Option<Secret>,
    current_password: Option<Secret>,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, |guard| {
        guard.authenticator_set_passphrase(passphrase, current_password)
    })
    .await
}

#[tauri::command]
pub async fn authenticator_start_over(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    passphrase: Secret,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, |guard| {
        guard.authenticator_start_over(passphrase)
    })
    .await
}
