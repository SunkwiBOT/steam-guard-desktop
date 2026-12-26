use guard_app::GuardApp;
use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{GuardKind, LoginBegin, LoginResult};
use steam_kit::secret::Secret;
use tauri::State;

use crate::commands::on_worker;

#[tauri::command]
pub async fn steam_guard_login_password(
    guard: State<'_, GuardApp>,
    steam_id: Option<String>,
    account_name: Option<String>,
    password: Secret,
) -> Result<LoginBegin, ErrorCode> {
    on_worker(guard, move |guard| {
        guard.steam_guard_login_password(steam_id.as_deref(), account_name, password)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_login_finish(
    guard: State<'_, GuardApp>,
    session_id: String,
    guard_kind: Option<GuardKind>,
    code: Option<Secret>,
) -> Result<LoginResult, ErrorCode> {
    on_worker(guard, move |guard| {
        guard.steam_guard_login_finish(&session_id, guard_kind, code)
    })
    .await
}

#[tauri::command(async)]
pub fn steam_guard_login_cancel(guard: State<'_, GuardApp>, session_id: String) {
    guard.steam_guard_login_cancel(&session_id);
}
