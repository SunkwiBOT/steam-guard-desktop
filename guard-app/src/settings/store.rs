use guard_core::error_code::ErrorCode;
use steam_kit::folders::Folders;
use steam_kit::logging;
use steam_kit::storage::rusqlite::{self, Connection, Transaction};
use steam_kit::storage::{put_setting, read_setting, Database};

use super::Settings;
use crate::policy::VaultPolicy;

pub struct SettingsStore {
    database: Database,
    policy: VaultPolicy,
    data: Settings,
    // ! The defaults stand in for stored settings that could not be read: saving them would erase the stored folders and colours.
    unread: bool,
}

impl SettingsStore {
    pub fn load(database: Database, policy: VaultPolicy) -> Self {
        let defaults = policy.default_settings();
        let read = database.read("read_settings", |connection| {
            read_settings(connection, &defaults)
        });
        let (mut data, unread) = match read {
            Ok(data) => (data, false),
            Err(error) => {
                logging::storage_error("load_settings", &error);
                (defaults.clone(), true)
            }
        };
        if !policy.accepts(&data) {
            data.vault_lock_interval = defaults.vault_lock_interval;
        }

        Self {
            database,
            policy,
            data,
            unread,
        }
    }

    pub fn data(&self) -> &Settings {
        &self.data
    }

    pub fn update(&mut self, change: impl FnOnce(&mut Settings)) -> Result<(), ErrorCode> {
        let previous = self.data.clone();
        change(&mut self.data);
        let saved = self.save();
        if saved.is_err() {
            self.data = previous;
        }
        saved
    }

    fn save(&self) -> Result<(), ErrorCode> {
        if self.unread {
            logging::write("action=save_settings status=refused reason=settings_unread");

            return Err(ErrorCode::SettingsSaveFailed);
        }
        if !self.policy.accepts(&self.data) {
            logging::write("action=save_settings status=refused reason=vault_policy");

            return Err(ErrorCode::SettingsSaveFailed);
        }

        self.database
            .transaction("save_settings", |transaction| {
                write_settings(transaction, &self.data)
            })
            .map_err(|_| ErrorCode::SettingsSaveFailed)
    }
}

fn read_settings(connection: &Connection, defaults: &Settings) -> rusqlite::Result<Settings> {
    Ok(Settings {
        language: read_setting(connection, "language")?.unwrap_or(defaults.language),
        close_to_tray: read_setting(connection, "close_to_tray")?.unwrap_or(defaults.close_to_tray),
        show_account_names: read_setting(connection, "show_account_names")?
            .unwrap_or(defaults.show_account_names),
        show_steam_ids: read_setting(connection, "show_steam_ids")?
            .unwrap_or(defaults.show_steam_ids),
        blur_codes: read_setting(connection, "blur_codes")?.unwrap_or(defaults.blur_codes),
        update_interval: read_setting(connection, "update_interval")?
            .unwrap_or(defaults.update_interval),
        search_scope: read_setting(connection, "search_scope")?.unwrap_or(defaults.search_scope),
        vault_lock_interval: read_setting(connection, "vault_lock_interval")?
            .unwrap_or(defaults.vault_lock_interval),
        last_update_check_at: read_setting::<Option<u64>>(connection, "last_update_check_at")?
            .flatten(),
        vault_offer_dismissed: read_setting(connection, "vault_offer_dismissed")?
            .unwrap_or(defaults.vault_offer_dismissed),
        folders: Folders::read(connection)?,
    })
}

fn write_settings(transaction: &Transaction<'_>, settings: &Settings) -> rusqlite::Result<()> {
    put_setting(transaction, "language", &settings.language)?;
    put_setting(transaction, "close_to_tray", &settings.close_to_tray)?;
    put_setting(
        transaction,
        "show_account_names",
        &settings.show_account_names,
    )?;
    put_setting(transaction, "show_steam_ids", &settings.show_steam_ids)?;
    put_setting(transaction, "blur_codes", &settings.blur_codes)?;
    put_setting(transaction, "update_interval", &settings.update_interval)?;
    put_setting(transaction, "search_scope", &settings.search_scope)?;
    put_setting(
        transaction,
        "vault_lock_interval",
        &settings.vault_lock_interval,
    )?;
    put_setting(
        transaction,
        "last_update_check_at",
        &settings.last_update_check_at,
    )?;
    put_setting(
        transaction,
        "vault_offer_dismissed",
        &settings.vault_offer_dismissed,
    )?;

    settings.folders.write(transaction)
}
