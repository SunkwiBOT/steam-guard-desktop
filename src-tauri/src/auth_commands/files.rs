// ! Every path comes from a native dialog opened here: a script in the page
// must choose neither the file that is read nor where the secrets are written.

use std::path::PathBuf;

use guard_app::dto::{BackupImportDto, SnapshotDto};
use guard_app::{GuardApp, PickKind};
use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{backup_file_name, BACKUP_EXTENSION};
use steam_kit::desktop::window;
use steam_kit::logging;
use steam_kit::secret::Secret;
use tauri::{AppHandle, State, Wry};
use tauri_plugin_dialog::FileDialogBuilder;

use crate::catalog;
use crate::commands::{on_worker, on_worker_then_tray};

// ! No filter: the GTK dialog is case-sensitive and would hide a `.mafile`, and the file of Steam's own application has no extension.
fn mafile_dialog(app: &AppHandle, guard: &GuardApp) -> FileDialogBuilder<Wry> {
    let locale = guard.settings().language.resolved();

    window::any_file_dialog(
        app,
        catalog::text(locale, "mafile_pick_title"),
        catalog::text(locale, "backup_all_files"),
    )
}

fn backup_dialog(app: &AppHandle, guard: &GuardApp, title: &'static str) -> FileDialogBuilder<Wry> {
    let locale = guard.settings().language.resolved();

    window::file_dialog(app, catalog::text(locale, title)).add_filter(
        catalog::text(locale, "backup_file_filter"),
        &[BACKUP_EXTENSION],
    )
}

fn pick_file(
    app: &AppHandle,
    guard: &GuardApp,
    kind: PickKind,
) -> Result<Option<String>, ErrorCode> {
    let dialog = match kind {
        PickKind::Mafile => mafile_dialog(app, guard),
        PickKind::Backup => backup_dialog(app, guard, "backup_pick_title"),
    };
    let Some(chosen) = dialog.blocking_pick_file() else {
        return Ok(None);
    };

    let path = chosen.into_path().map_err(|_| ErrorCode::IoError)?;
    let display_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();

    guard.pick_path(kind, path);
    Ok(Some(display_name))
}

fn choose_backup_target(app: &AppHandle, guard: &GuardApp) -> Result<Option<PathBuf>, ErrorCode> {
    backup_dialog(app, guard, "backup_export_title")
        .set_file_name(backup_file_name())
        .blocking_save_file()
        .map(|chosen| {
            chosen
                .into_path()
                .map_err(|_| ErrorCode::BackupTargetUnsafe)
        })
        .transpose()
}

#[tauri::command]
pub async fn steam_guard_pick_file(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    kind: PickKind,
) -> Result<Option<String>, ErrorCode> {
    on_worker(guard, move |guard| {
        logging::run("steam_guard_pick_file", || pick_file(&app, guard, kind))
    })
    .await
}

#[tauri::command(async)]
pub fn steam_guard_clear_picked_file(guard: State<'_, GuardApp>, kind: PickKind) {
    guard.steam_guard_clear_picked_file(kind);
}

#[tauri::command]
pub async fn steam_guard_import(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    passkey: Option<Secret>,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker_then_tray(&app, guard, |guard| guard.steam_guard_import(passkey)).await
}

#[tauri::command]
pub async fn steam_guard_export_backup(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    steam_id: Option<String>,
    password: Option<Secret>,
) -> Result<Option<usize>, ErrorCode> {
    on_worker(guard, move |guard| {
        let Some(path) = choose_backup_target(&app, guard)? else {
            return Ok(None);
        };

        guard
            .export_backup_to(&path, steam_id.as_deref(), password)
            .map(Some)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_import_backup(
    app: AppHandle,
    guard: State<'_, GuardApp>,
    password: Option<Secret>,
) -> Result<BackupImportDto, ErrorCode> {
    on_worker_then_tray(&app, guard, |guard| {
        guard.steam_guard_import_backup(password)
    })
    .await
}
