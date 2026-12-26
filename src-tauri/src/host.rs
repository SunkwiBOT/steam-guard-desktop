use guard_app::{Host, STATE_CHANGED};
use serde_json::Value;
use steam_kit::desktop::tray;
use steam_kit::events;
use tauri::{AppHandle, Emitter};

pub struct DesktopHost(pub AppHandle);

impl Host for DesktopHost {
    fn emit(&self, event: &str, payload: Value) {
        let _ = self.0.emit(event, payload);

        if matches!(
            event,
            events::ACCOUNTS_CHANGED | STATE_CHANGED | events::VAULT_LOCKED
        ) {
            tray::refresh_menu(&self.0);
        }
    }
}
