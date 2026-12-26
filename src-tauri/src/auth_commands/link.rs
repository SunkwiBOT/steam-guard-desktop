use guard_app::dto::SnapshotDto;
use guard_app::GuardApp;
use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::LinkStart;
use steam_kit::secret::Secret;
use tauri::{AppHandle, State};

use crate::commands::{on_worker, on_worker_then_tray};

#[tauri::command]
pub async fn steam_guard_link_start(
    guard: State<'_, GuardApp>,
    steam_id: String,
) -> Result<LinkStart, ErrorCode> {
    on_worker(guard, move |guard| guard.steam_guard_link_start(&steam_id)).await
}

#[tauri::command]
pub async fn steam_guard_link_finalize(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    session_id: String,
    confirm_code: Secret,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, move |guard| {
        guard.steam_guard_link_finalize(&session_id, confirm_code)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_link_transfer_start(
    guard: State<'_, GuardApp>,
    session_id: String,
) -> Result<(), ErrorCode> {
    on_worker(guard, move |guard| {
        guard.steam_guard_link_transfer_start(&session_id)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_link_transfer_finish(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    session_id: String,
    sms_code: Secret,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, move |guard| {
        guard.steam_guard_link_transfer_finish(&session_id, sms_code)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_link_revoke(
    guard: State<'_, GuardApp>,
    session_id: String,
    revocation_code: Secret,
) -> Result<(), ErrorCode> {
    on_worker(guard, move |guard| {
        guard.steam_guard_link_revoke(&session_id, revocation_code)
    })
    .await
}

#[tauri::command(async)]
pub fn steam_guard_link_cancel(guard: State<'_, GuardApp>, session_id: String) {
    guard.steam_guard_link_cancel(&session_id);
}
