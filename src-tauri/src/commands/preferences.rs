use guard_app::dto::{AppInfoDto, CreatedFolderDto, SnapshotDto};
use guard_app::GuardApp;
use guard_core::error_code::ErrorCode;
use steam_kit::desktop::{autostart, tray};
use steam_kit::locale::Language;
use steam_kit::logging;
use steam_kit::preferences::{SearchScope, UpdateInterval, VaultLockInterval};
use tauri::{AppHandle, State};

#[tauri::command(async)]
pub fn app_info() -> AppInfoDto {
    guard_app::app_info()
}

#[tauri::command(async)]
pub fn set_language(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    language: Language,
) -> Result<SnapshotDto, ErrorCode> {
    let snapshot = guard.set_language(language)?;
    tray::refresh_menu(&app);
    Ok(snapshot)
}

#[tauri::command(async)]
pub fn set_close_to_tray(
    guard: State<'_, GuardApp>,
    close_to_tray: bool,
) -> Result<SnapshotDto, ErrorCode> {
    guard.set_close_to_tray(close_to_tray)
}

#[tauri::command(async)]
pub fn set_update_interval(
    guard: State<'_, GuardApp>,
    interval: UpdateInterval,
) -> Result<SnapshotDto, ErrorCode> {
    guard.set_update_interval(interval)
}

#[tauri::command(async)]
pub fn set_vault_lock_interval(
    guard: State<'_, GuardApp>,
    interval: VaultLockInterval,
) -> Result<SnapshotDto, ErrorCode> {
    guard.set_vault_lock_interval(interval)
}

#[tauri::command(async)]
pub fn set_show_account_names(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    visible: bool,
) -> Result<SnapshotDto, ErrorCode> {
    let snapshot = guard.set_show_account_names(visible)?;
    tray::refresh_menu(&app);
    Ok(snapshot)
}

#[tauri::command(async)]
pub fn set_steam_ids_visible(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    visible: bool,
) -> Result<SnapshotDto, ErrorCode> {
    let snapshot = guard.set_steam_ids_visible(visible)?;
    tray::refresh_menu(&app);
    Ok(snapshot)
}

#[tauri::command(async)]
pub fn set_blur_codes(guard: State<'_, GuardApp>, enabled: bool) -> Result<SnapshotDto, ErrorCode> {
    guard.set_blur_codes(enabled)
}

#[tauri::command(async)]
pub fn set_vault_offer_dismissed(guard: State<'_, GuardApp>) -> Result<SnapshotDto, ErrorCode> {
    guard.set_vault_offer_dismissed()
}

#[tauri::command(async)]
pub fn set_search_scope(
    guard: State<'_, GuardApp>,
    scope: SearchScope,
) -> Result<SnapshotDto, ErrorCode> {
    guard.set_search_scope(scope)
}

#[tauri::command(async)]
pub fn create_folder(
    guard: State<'_, GuardApp>,
    name: String,
    color: Option<String>,
    icon: Option<String>,
) -> Result<CreatedFolderDto, ErrorCode> {
    guard.create_folder(&name, color.as_deref(), icon.as_deref())
}

#[tauri::command(async)]
pub fn update_folder(
    guard: State<'_, GuardApp>,
    id: String,
    name: String,
    color: Option<String>,
    icon: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    guard.update_folder(&id, &name, color.as_deref(), icon.as_deref())
}

#[tauri::command(async)]
pub fn delete_folder(guard: State<'_, GuardApp>, id: String) -> Result<SnapshotDto, ErrorCode> {
    guard.delete_folder(&id)
}

#[tauri::command(async)]
pub fn assign_folder(
    guard: State<'_, GuardApp>,
    steam_id: String,
    folder_id: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    guard.assign_folder(&steam_id, folder_id.as_deref())
}

#[tauri::command(async)]
pub fn set_account_color(
    guard: State<'_, GuardApp>,
    steam_id: String,
    color: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    guard.set_account_color(&steam_id, color.as_deref())
}

#[tauri::command(async)]
pub fn set_folder_color(
    guard: State<'_, GuardApp>,
    id: String,
    color: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    guard.set_folder_color(&id, color.as_deref())
}

#[tauri::command(async)]
pub fn set_folder_icon(
    guard: State<'_, GuardApp>,
    id: String,
    icon: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    guard.set_folder_icon(&id, icon.as_deref())
}

pub fn refresh_autostart(app: &AppHandle) -> Option<bool> {
    autostart::refresh(app)
        .inspect_err(|_| {
            logging::write("action=refresh_autostart status=failed category=autostart_failed");
        })
        .ok()
}

#[tauri::command(async)]
pub fn autostart_status(app: AppHandle) -> Result<bool, ErrorCode> {
    logging::read("autostart_status", || Ok(autostart::status(&app)?))
}

#[tauri::command(async)]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, ErrorCode> {
    logging::run("set_autostart", || Ok(autostart::set(&app, enabled)?))
}

// ! Without `async`: it must run on the main thread.
#[tauri::command]
pub fn tray_shown(app: AppHandle) -> bool {
    tray::is_shown(&app)
}
