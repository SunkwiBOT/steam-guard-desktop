use guard_app::{GuardApp, VaultPolicy};
use guard_core::error_code::ErrorCode;
use guard_core::schema::SCHEMA;
use guard_core::APP;
use steam_kit::desktop::exit::{ExitGate, ExitRefusal};
use steam_kit::desktop::startup::{self, StartupTexts};
use tauri::{AppHandle, Manager};

use crate::host::DesktopHost;
use crate::{catalog, paths};

pub fn open(app: &AppHandle) -> GuardApp {
    let opened = startup::open_database(
        APP.name,
        env!("CARGO_PKG_REPOSITORY"),
        &paths::database_path(),
        &SCHEMA,
        startup_texts,
    );

    GuardApp::new(opened, VaultPolicy::Optional, DesktopHost(app.clone()))
}

fn startup_texts(locale: &'static str) -> StartupTexts {
    StartupTexts {
        newer: catalog::text(locale, "startup_database_newer"),
        download: catalog::text(locale, "startup_download_latest"),
        quit: catalog::text(locale, "tray_quit"),
        in_use: catalog::text(locale, "error_database_in_use"),
        failed: catalog::text(locale, "startup_database_open_failed"),
    }
}

pub const EXIT: ExitGate = ExitGate {
    title: APP.name,
    refusal: exit_refusal,
};

fn exit_refusal(app: &AppHandle) -> Option<ExitRefusal> {
    let guard = app.state::<GuardApp>();
    let reason = guard.exit_blocker()?;
    let message = match reason {
        ErrorCode::LinkInFlight => "exit_blocked_link_in_flight",
        _ => "error_authenticator_not_saved",
    };

    Some(ExitRefusal {
        reason: reason.as_str(),
        message: catalog::text(guard.settings().language.resolved(), message),
    })
}
