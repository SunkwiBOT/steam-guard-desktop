use guard_app::dto::{SettingsDto, SnapshotDto};
use guard_app::GuardApp;
use guard_core::error_code::ErrorCode;
use steam_kit::desktop::tray;
use tauri::{AppHandle, State};

use super::on_worker_then_tray;

#[tauri::command(async)]
pub fn default_settings(guard: State<'_, GuardApp>) -> SettingsDto {
    guard.default_settings()
}

#[tauri::command(async)]
pub fn snapshot(guard: State<'_, GuardApp>) -> SnapshotDto {
    guard.snapshot()
}

#[tauri::command(async)]
pub fn refresh(app: AppHandle, guard: State<'_, GuardApp>) -> SnapshotDto {
    tray::refresh_menu(&app);
    guard.refresh()
}

#[tauri::command]
pub async fn profile_refresh(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    steam_id: String,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, move |guard| guard.profile_refresh(&steam_id)).await
}

#[tauri::command(async)]
pub fn frontend_ready(guard: State<'_, GuardApp>) {
    guard.frontend_ready();
}
