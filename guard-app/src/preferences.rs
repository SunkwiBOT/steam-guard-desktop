use guard_core::error_code::ErrorCode;
use guard_core::APP;
use steam_kit::authenticator::BACKUP_EXTENSION;
use steam_kit::locale::Language;
use steam_kit::logging;
use steam_kit::preferences::{SearchScope, UpdateInterval, VaultLockInterval};

use crate::app::GuardApp;
use crate::dto::{AppInfoDto, SettingsDto, SnapshotDto};
use crate::policy::VaultPolicy;
use crate::settings::Settings;
use crate::snapshots::settings_dto;

pub fn app_info() -> AppInfoDto {
    AppInfoDto {
        name: APP.name.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        repository: env!("CARGO_PKG_REPOSITORY").to_string(),
        backup_extension: BACKUP_EXTENSION.to_string(),
    }
}

impl GuardApp {
    pub(crate) fn set_preference(
        &self,
        name: &'static str,
        change: impl FnOnce(&mut Settings),
    ) -> Result<SnapshotDto, ErrorCode> {
        logging::run(name, || {
            self.update_settings(change)?;
            Ok(self.snapshot())
        })
    }

    pub fn default_settings(&self) -> SettingsDto {
        settings_dto(&self.policy().default_settings())
    }

    pub fn set_language(&self, language: Language) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("set_language", |settings| settings.language = language)
    }

    pub fn set_close_to_tray(&self, close_to_tray: bool) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("set_close_to_tray", |settings| {
            settings.close_to_tray = close_to_tray;
        })
    }

    pub fn set_update_interval(&self, interval: UpdateInterval) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("set_update_interval", |settings| {
            settings.update_interval = interval;
        })
    }

    // ! Under `Required`, whoever cannot open the vault must not decide how long it stays open.
    pub fn set_vault_lock_interval(
        &self,
        interval: VaultLockInterval,
    ) -> Result<SnapshotDto, ErrorCode> {
        logging::run("set_vault_lock_interval", || {
            {
                let _vault = match self.policy() {
                    VaultPolicy::Optional => None,
                    VaultPolicy::Required => Some(self.open_vault()?),
                };
                self.update_settings(|settings| settings.vault_lock_interval = interval)?;
            }

            Ok(self.snapshot())
        })
    }

    pub fn set_show_account_names(&self, visible: bool) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("set_show_account_names", |settings| {
            settings.show_account_names = visible;
        })
    }

    pub fn set_steam_ids_visible(&self, visible: bool) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("set_steam_ids_visible", |settings| {
            settings.show_steam_ids = visible;
        })
    }

    pub fn set_blur_codes(&self, enabled: bool) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("set_blur_codes", |settings| settings.blur_codes = enabled)
    }

    pub fn set_vault_offer_dismissed(&self) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("set_vault_offer_dismissed", |settings| {
            settings.vault_offer_dismissed = true;
        })
    }

    pub fn set_search_scope(&self, scope: SearchScope) -> Result<SnapshotDto, ErrorCode> {
        self.set_preference("set_search_scope", |settings| settings.search_scope = scope)
    }
}
