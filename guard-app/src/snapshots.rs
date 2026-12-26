use std::collections::BTreeMap;

use guard_core::profile::Profile;
use steam_kit::authenticator::{VaultStatus, VaultStatusDto};
use steam_kit::logging;

use crate::app::GuardApp;
use crate::base64;
use crate::dto::{AccountDto, FolderDto, SettingsDto, SnapshotDto};
use crate::policy::VaultPolicy;
use crate::settings::Settings;

pub struct AccountList {
    pub accounts: Vec<AccountDto>,
    pub vault: VaultStatus,
}

impl GuardApp {
    pub fn account_list(&self, masked: bool) -> AccountList {
        let settings = self.settings();
        let (vault, stored, configured, pending) = {
            let mut authenticator = self.authenticator();
            authenticator.read_again_if_unread();
            if let Some(warning) = authenticator.take_recovery_warning() {
                logging::write(&format!("action=recover_link status=failed {warning}"));
            }

            let closed = authenticator.is_locked() || self.policy().needs_password(&authenticator);
            let pending: Vec<(String, String)> = authenticator
                .pending_ids()
                .into_iter()
                .map(|steam_id| {
                    let account_name = (!closed)
                        .then(|| authenticator.account_name(&steam_id).ok())
                        .flatten()
                        .unwrap_or_default();
                    (steam_id, account_name)
                })
                .collect();
            (
                authenticator.status(),
                (!closed).then(|| authenticator.accounts()),
                authenticator.configured_ids(),
                pending,
            )
        };
        let profiles: BTreeMap<String, Profile> = match self.profiles().all() {
            Ok(profiles) => profiles
                .into_iter()
                .map(|profile| (profile.steam_id.to_string(), profile))
                .collect(),
            Err(error) => {
                logging::write(&format!("action=read_profiles status=failed error={error}"));
                BTreeMap::new()
            }
        };

        let dto = |steam_id: String, account_name: String, has_tokens: bool, pending: bool| {
            account_dto(
                steam_id,
                account_name,
                has_tokens,
                pending,
                &profiles,
                &settings,
                masked,
            )
        };
        let mut accounts: Vec<AccountDto> = match stored {
            None => configured
                .into_iter()
                .map(|steam_id| dto(steam_id, String::new(), false, false))
                .collect(),
            Some(stored) => stored
                .into_iter()
                .map(|account| {
                    dto(
                        account.steam_id,
                        account.account_name,
                        account.has_tokens,
                        false,
                    )
                })
                .collect(),
        };
        accounts.extend(
            pending
                .into_iter()
                .map(|(steam_id, account_name)| dto(steam_id, account_name, false, true)),
        );
        accounts.sort_by_cached_key(|account| {
            (
                account.display_name.to_lowercase(),
                account.steam_id.clone(),
            )
        });
        AccountList { accounts, vault }
    }

    pub fn snapshot(&self) -> SnapshotDto {
        let (settings, revision, lock_in_seconds) = {
            let inner = self.lock();
            let settings = inner.settings.data().clone();
            (
                settings,
                self.next_snapshot_revision(),
                inner.vault_lock_in_seconds(),
            )
        };
        let masked = !settings.show_account_names;
        let mut list = self.account_list(masked);
        let on_server = self.policy() == VaultPolicy::Required;
        // ! A server's own folders mean nothing to a page opened on another machine.
        if on_server {
            list.vault.path.clear();
        }
        let folders = settings
            .folders
            .list
            .iter()
            .map(|folder| FolderDto {
                id: folder.id.clone(),
                name: folder.name.clone(),
                account_count: list
                    .accounts
                    .iter()
                    .filter(|account| account.folder_id.as_deref() == Some(folder.id.as_str()))
                    .count(),
                color: folder.color.clone(),
                icon: folder.icon.clone(),
            })
            .collect();
        SnapshotDto {
            revision,
            accounts: list.accounts,
            vault: VaultStatusDto {
                status: list.vault,
                lock_in_seconds,
            },
            settings: settings_dto(&settings),
            folders,
            masked,
            // ! The desktop says it itself, before its window opens.
            recovered_database: self
                .recovered_database()
                .filter(|_| on_server)
                .map(str::to_string),
        }
    }

    pub fn refresh(&self) -> SnapshotDto {
        logging::write("action=refresh status=requested");
        self.snapshot()
    }
}

fn account_dto(
    steam_id: String,
    account_name: String,
    has_tokens: bool,
    pending: bool,
    profiles: &BTreeMap<String, Profile>,
    settings: &Settings,
    masked: bool,
) -> AccountDto {
    let profile = profiles.get(&steam_id);
    let persona_name = profile
        .map(|profile| profile.persona_name.clone())
        .unwrap_or_default();
    let account_name = if masked { String::new() } else { account_name };
    let display_name = [persona_name.as_str(), account_name.as_str()]
        .into_iter()
        .find(|name| !name.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| fallback_name(&steam_id, settings.show_steam_ids));
    AccountDto {
        initial: initial(&display_name),
        avatar: profile
            .and_then(|profile| profile.avatar.as_ref())
            .and_then(|(bytes, mime)| base64::data_url(bytes, mime)),
        profile_fetched_at: profile.map(|profile| profile.fetched_at),
        color: settings
            .folders
            .account_color(&steam_id)
            .map(str::to_string),
        folder_id: settings
            .folders
            .account_folder(&steam_id)
            .map(str::to_string),
        steam_id,
        account_name,
        persona_name,
        display_name,
        has_tokens,
        pending,
    }
}

fn fallback_name(steam_id: &str, show_steam_ids: bool) -> String {
    if show_steam_ids {
        steam_id.to_string()
    } else {
        "******".to_string()
    }
}

fn initial(display_name: &str) -> String {
    match display_name.trim().chars().next() {
        Some(character) => character.to_uppercase().to_string(),
        None => "?".to_string(),
    }
}

pub(crate) fn settings_dto(settings: &Settings) -> SettingsDto {
    SettingsDto {
        language: settings.language,
        resolved_language: settings.language.resolved().to_string(),
        close_to_tray: settings.close_to_tray,
        show_account_names: settings.show_account_names,
        show_steam_ids: settings.show_steam_ids,
        blur_codes: settings.blur_codes,
        update_interval: settings.update_interval,
        search_scope: settings.search_scope,
        vault_lock_interval: settings.vault_lock_interval,
        last_update_check_at: settings.last_update_check_at,
        vault_offer_dismissed: settings.vault_offer_dismissed,
    }
}
