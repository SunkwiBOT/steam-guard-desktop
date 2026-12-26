use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{CodeInfo, ConfirmationItem, Mafile, SteamGuardFlows};
use steam_kit::error_code::ErrorCode as KitCode;
use steam_kit::logging::{self, auth_error};
use steam_kit::secret::{revealed, Secret};

use crate::app::GuardApp;
use crate::dto::SnapshotDto;
use crate::picked::{PickKind, PickedFile};

impl GuardApp {
    pub fn steam_guard_code(&self, steam_id: &str) -> Result<CodeInfo, ErrorCode> {
        logging::read("steam_guard_code", || {
            let code = self.vault().and_then(|vault| vault.code(steam_id));

            code.map_err(|error| error.code().into())
        })
    }

    pub fn steam_guard_revocation_code(&self, steam_id: &str) -> Result<String, ErrorCode> {
        logging::read("steam_guard_revocation_code", || {
            let code = self
                .vault()
                .and_then(|vault| vault.revocation_code(steam_id));

            code.map_err(|error| error.code().into())
        })
    }

    pub fn account_login_name(&self, steam_id: &str) -> Result<String, ErrorCode> {
        logging::read("account_login_name", || self.login_name(steam_id))
    }

    pub(crate) fn login_name(&self, steam_id: &str) -> Result<String, ErrorCode> {
        let stored = self.vault().and_then(|vault| vault.account_name(steam_id));

        match stored {
            Ok(name) if !name.is_empty() => Ok(name),
            Err(error) if error.code() != KitCode::AuthenticatorMissing => Err(error.code().into()),
            _ => self
                .account_name(steam_id)
                .ok_or(ErrorCode::AuthenticatorMissing),
        }
    }

    pub fn steam_guard_import(&self, passkey: Option<Secret>) -> Result<SnapshotDto, ErrorCode> {
        const ACTION: &str = "steam_guard_import";
        let picked = self.picked(PickKind::Mafile)?;

        logging::run(ACTION, || {
            let stored = self
                .vault()
                .and_then(|mut vault| match &*picked {
                    PickedFile::OnDisk(path) => vault.import(path, revealed(&passkey), None),
                    PickedFile::Uploaded {
                        name,
                        content,
                        manifest,
                    } => vault.import_content(
                        Mafile {
                            name,
                            body: content,
                            manifest: manifest.as_ref().map(|manifest| manifest.as_slice()),
                        },
                        revealed(&passkey),
                        None,
                    ),
                })
                .map_err(|error| auth_error(ACTION, &error))?;

            self.steam_guard_clear_picked_file(PickKind::Mafile);
            self.fetch_profiles(vec![stored.steam_id]);
            Ok(self.vault_snapshot())
        })
    }

    pub fn steam_guard_confirmations(
        &self,
        steam_id: &str,
    ) -> Result<Vec<ConfirmationItem>, ErrorCode> {
        const ACTION: &str = "steam_guard_confirmations";

        logging::run(ACTION, || {
            Ok(self.flows().read_confirmations(ACTION, steam_id)?)
        })
    }

    pub fn steam_guard_confirmation_action(
        &self,
        steam_id: &str,
        id: &str,
        nonce: &str,
        accept: bool,
    ) -> Result<(), ErrorCode> {
        const ACTION: &str = "steam_guard_confirmation_action";

        logging::run(ACTION, || {
            Ok(self
                .flows()
                .answer_confirmation(ACTION, steam_id, id, nonce, accept)?)
        })
    }

    pub fn steam_guard_remove(
        &self,
        steam_id: &str,
        revocation_code: Option<Secret>,
    ) -> Result<SnapshotDto, ErrorCode> {
        const ACTION: &str = "steam_guard_remove";

        logging::run(ACTION, || {
            self.flows()
                .remove_from_steam(ACTION, steam_id, revealed(&revocation_code))?;

            self.forget_account(steam_id);
            Ok(self.vault_snapshot())
        })
    }

    // ! Local only: the authenticator stays active on Steam.
    pub fn steam_guard_forget(&self, steam_id: &str) -> Result<SnapshotDto, ErrorCode> {
        const ACTION: &str = "steam_guard_forget";

        logging::run(ACTION, || {
            let failed = |error| auth_error(ACTION, &error);
            let unfinished = self
                .vault()
                .and_then(|mut vault| vault.forget_local(steam_id))
                .map_err(failed)?;
            if let Some(mut link) = unfinished {
                let active = link.is_active_on_steam();
                self.authenticator()
                    .settle_unfinished(link, active)
                    .map_err(failed)?;
            }

            self.forget_account(steam_id);
            Ok(self.vault_snapshot())
        })
    }

    fn forget_account(&self, steam_id: &str) {
        let removed = steam_id
            .parse()
            .map_err(|_| ErrorCode::InvalidSteamId)
            .and_then(|numeric| {
                self.profiles()
                    .remove(numeric)
                    .map_err(|error| error.code().into())
            });
        if let Err(error) = removed {
            logging::write(&format!(
                "action=forget_profile status=failed error={error}"
            ));
        }

        if let Err(error) =
            self.update_settings(|settings| settings.folders.forget_account(steam_id))
        {
            logging::write(&format!(
                "action=forget_account_settings status=failed error={error}"
            ));
        }
    }
}
