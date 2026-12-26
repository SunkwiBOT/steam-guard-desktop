use guard_app::GuardApp;
use guard_core::error_code::ErrorCode;
use steam_kit::desktop::clipboard;
use steam_kit::desktop::tray::{self, Tray, TrayContent};
use steam_kit::desktop::window::show_main_window;
use steam_kit::logging;
use tauri::menu::{MenuItem, MenuItemKind};
use tauri::{AppHandle, Emitter, Manager};

use crate::catalog;
use crate::state::EXIT;

const ACCOUNT_PREFIX: &str = "account:";

pub const TRAY: Tray = Tray {
    id: "steam-guard-desktop-tray",
    exit: EXIT,
    content,
    on_menu_event,
};

fn content(app: &AppHandle) -> tauri::Result<TrayContent> {
    let guard = app.state::<GuardApp>();
    let settings = guard.settings();
    let locale = settings.language.resolved();
    let list = guard.account_list(!settings.show_account_names);
    let mut entries = Vec::with_capacity(list.accounts.len() + 1);

    if list.accounts.is_empty() {
        entries.push(tray::note(app, catalog::text(locale, "tray_no_accounts"))?);
    } else if list.vault.locked {
        entries.push(tray::note(app, catalog::text(locale, "tray_locked"))?);
    }
    for account in &list.accounts {
        entries.push(MenuItemKind::MenuItem(MenuItem::with_id(
            app,
            format!("{ACCOUNT_PREFIX}{}", account.steam_id),
            tray::menu_label(&account.display_name),
            !list.vault.locked && !account.pending,
            None::<&str>,
        )?));
    }

    Ok(TrayContent {
        open: catalog::text(locale, "tray_open"),
        actions: Vec::new(),
        entries,
        quit: catalog::text(locale, "tray_quit"),
    })
}

fn on_menu_event(app: &AppHandle, id: &str) {
    if let Some(steam_id) = id.strip_prefix(ACCOUNT_PREFIX) {
        copy_code(app, steam_id);
    }
}

// ! Never logs the copied code.
fn copy_code(app: &AppHandle, steam_id: &str) {
    let guard = app.state::<GuardApp>();
    if guard.vault_status().locked {
        show_main_window(app);
        return;
    }

    match guard.steam_guard_code(steam_id) {
        Err(error) => report_copy_failure(app, error),
        Ok(info) => {
            let handle = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                match clipboard::write_text(&handle, info.code, "copy_tray_code") {
                    Ok(()) => logging::write("action=copy_tray_code status=succeeded"),
                    Err(error) => report_copy_failure(&handle, error.into()),
                }
            });
        }
    }
}

// ! A tray click has no surface of its own: without the window, the user would paste whatever the clipboard held before.
fn report_copy_failure(app: &AppHandle, code: ErrorCode) {
    logging::write(&format!("action=copy_tray_code status=failed error={code}"));
    show_main_window(app);
    let _ = app.emit("tray-copy-failed", code);
}
