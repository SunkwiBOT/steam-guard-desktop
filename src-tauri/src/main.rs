#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use guard_app::{GuardApp, LOG_FILE};
use guard_core::APP;
use steam_guard_desktop_lib::state::{self, EXIT};
use steam_guard_desktop_lib::tray::TRAY;
use steam_guard_desktop_lib::{auth_commands, catalog, commands, open_url, paths};
use steam_kit::desktop::release_notes::ReleaseNotes;
use steam_kit::desktop::updates::{self, PendingUpdate};
use steam_kit::desktop::{startup, tray, window};
use steam_kit::logging;
use tauri::{Manager, WindowEvent};

fn main() {
    updates::exit_if_selftest();
    window::prepare_display(APP.name);
    // ! Before the state is built, so a database that cannot be opened leaves a trace.
    logging::init(&paths::config_dir(), LOG_FILE);
    logging::log_panics();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            window::show_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None::<Vec<&str>>,
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(PendingUpdate::default())
        .manage(ReleaseNotes::new(APP, env!("CARGO_PKG_REPOSITORY")))
        .invoke_handler(tauri::generate_handler![
            commands::snapshots::snapshot,
            commands::snapshots::refresh,
            commands::preferences::app_info,
            commands::preferences::set_language,
            commands::preferences::set_close_to_tray,
            commands::preferences::set_update_interval,
            commands::preferences::set_vault_lock_interval,
            commands::preferences::set_show_account_names,
            commands::preferences::set_steam_ids_visible,
            commands::preferences::set_blur_codes,
            commands::preferences::set_search_scope,
            commands::preferences::set_vault_offer_dismissed,
            commands::preferences::create_folder,
            commands::preferences::update_folder,
            commands::preferences::delete_folder,
            commands::preferences::assign_folder,
            commands::preferences::set_account_color,
            commands::preferences::set_folder_color,
            commands::preferences::set_folder_icon,
            commands::preferences::autostart_status,
            commands::preferences::set_autostart,
            commands::preferences::tray_shown,
            commands::updates::check_for_update,
            commands::updates::download_update,
            commands::updates::apply_update,
            commands::snapshots::profile_refresh,
            commands::logs::logs_snapshot,
            commands::logs::logs_open_directory,
            commands::logs::log_frontend_error,
            open_url::open_release_link,
            open_url::open_url,
            commands::clipboard::clipboard_write_text,
            auth_commands::vault::authenticator_unlock,
            auth_commands::vault::authenticator_lock,
            auth_commands::vault::authenticator_set_passphrase,
            auth_commands::vault::authenticator_start_over,
            auth_commands::guard::steam_guard_code,
            auth_commands::guard::steam_guard_revocation_code,
            auth_commands::guard::account_login_name,
            auth_commands::files::steam_guard_import,
            auth_commands::guard::steam_guard_confirmations,
            auth_commands::guard::steam_guard_confirmation_action,
            auth_commands::guard::steam_guard_remove,
            auth_commands::guard::steam_guard_forget,
            auth_commands::files::steam_guard_pick_file,
            auth_commands::files::steam_guard_export_backup,
            auth_commands::files::steam_guard_import_backup,
            auth_commands::login::steam_guard_login_password,
            auth_commands::login::steam_guard_login_finish,
            auth_commands::login::steam_guard_login_cancel,
            auth_commands::link::steam_guard_link_start,
            auth_commands::link::steam_guard_link_finalize,
            auth_commands::link::steam_guard_link_transfer_start,
            auth_commands::link::steam_guard_link_transfer_finish,
            auth_commands::link::steam_guard_link_revoke,
            auth_commands::link::steam_guard_link_cancel,
            auth_commands::files::steam_guard_clear_picked_file,
            commands::snapshots::default_settings,
            commands::snapshots::frontend_ready,
        ])
        .setup(|app| {
            logging::write(&format!(
                "start: {} {}",
                app.package_info().name,
                app.package_info().version
            ));
            let autostart = commands::preferences::refresh_autostart(app.handle())
                .map_or_else(|| "unknown".to_owned(), |enabled| enabled.to_string());
            logging::write(&format!(
                "environment: os={} arch={} debug={} autostart={autostart}",
                std::env::consts::OS,
                std::env::consts::ARCH,
                cfg!(debug_assertions)
            ));
            let guard = app.state::<GuardApp>();
            let vault = guard.vault_status();
            logging::write(&format!(
                "vault: {vault} load_error={}",
                vault.error.is_some()
            ));
            if let Some(backup) = guard.recovered_database() {
                let locale = guard.settings().language.resolved();
                let text = catalog::text(locale, "startup_database_recovered");
                startup::report_recovered_database(app.handle(), APP.name, text, backup);
            }
            if let Some(main_window) = app.get_webview_window(window::MAIN_WINDOW) {
                let icon = include_bytes!("../icons/128x128.png");
                window::set_icon(&main_window, icon, "steamguard");
            }
            tray::install(app.handle(), TRAY);
            guard.start_vault_lock_loop();
            updates::cleanup_stale_backup();
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let guard = window.app_handle().state::<GuardApp>();
                EXIT.close(window, api, guard.settings().close_to_tray);
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to build the main window");

    // ! After `build`, so a second launch has already handed over
    // to the first one, and before `run`, which opens the window.
    app.manage(state::open(app.handle()));

    app.run(|app_handle, event| match event {
        tauri::RunEvent::Exit => logging::write("exit: normal"),
        // ! Closing every window on macOS leaves the app running in the Dock, and a Dock click raises it again.
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen { .. } => window::show_main_window(app_handle),
        tauri::RunEvent::ExitRequested { api, .. } if EXIT.blocks(app_handle) => {
            api.prevent_exit();
        }
        _ => {}
    });
}
