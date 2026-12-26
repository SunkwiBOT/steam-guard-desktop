use guard_app::dto::SnapshotDto;
use guard_app::GuardApp;
use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{CodeInfo, ConfirmationItem};
use steam_kit::secret::Secret;
use tauri::{AppHandle, State};

use crate::commands::{on_worker, on_worker_then_tray};

#[tauri::command(async)]
pub fn steam_guard_code(
    guard: State<'_, GuardApp>,
    steam_id: String,
) -> Result<CodeInfo, ErrorCode> {
    guard.steam_guard_code(&steam_id)
}

#[tauri::command(async)]
pub fn steam_guard_revocation_code(
    guard: State<'_, GuardApp>,
    steam_id: String,
) -> Result<String, ErrorCode> {
    guard.steam_guard_revocation_code(&steam_id)
}

#[tauri::command(async)]
pub fn account_login_name(
    guard: State<'_, GuardApp>,
    steam_id: String,
) -> Result<String, ErrorCode> {
    guard.account_login_name(&steam_id)
}

#[tauri::command]
pub async fn steam_guard_confirmations(
    guard: State<'_, GuardApp>,
    steam_id: String,
) -> Result<Vec<ConfirmationItem>, ErrorCode> {
    on_worker(guard, move |guard| {
        guard.steam_guard_confirmations(&steam_id)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_confirmation_action(
    guard: State<'_, GuardApp>,
    steam_id: String,
    id: String,
    nonce: String,
    accept: bool,
) -> Result<(), ErrorCode> {
    on_worker(guard, move |guard| {
        guard.steam_guard_confirmation_action(&steam_id, &id, &nonce, accept)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_remove(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    steam_id: String,
    revocation_code: Option<Secret>,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, move |guard| {
        guard.steam_guard_remove(&steam_id, revocation_code)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_forget(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    steam_id: String,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, move |guard| {
        guard.steam_guard_forget(&steam_id)
    })
    .await
}
