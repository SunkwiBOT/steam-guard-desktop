use std::time::Duration;

use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{AuthError, Authenticator, SteamGuardFlows, VaultStatus};
use steam_kit::error_code::ErrorCode as KitCode;
use steam_kit::logging::{self, auth_error};
use steam_kit::secret::{revealed, Secret};

use crate::app::GuardApp;
use crate::dto::SnapshotDto;
use crate::policy::VaultPolicy;

enum Refusal {
    Vault(AuthError),
    Rule(ErrorCode),
}

impl From<AuthError> for Refusal {
    fn from(error: AuthError) -> Self {
        Self::Vault(error)
    }
}

impl From<ErrorCode> for Refusal {
    fn from(code: ErrorCode) -> Self {
        Self::Rule(code)
    }
}

impl Refusal {
    fn log(self, action: &'static str) -> ErrorCode {
        match self {
            Self::Vault(error) => auth_error(action, &error).into(),
            Self::Rule(code) => {
                logging::failure(action, code, "");
                code
            }
        }
    }
}

impl GuardApp {
    pub fn vault_status(&self) -> VaultStatus {
        self.authenticator().status()
    }

    pub(crate) fn vault_snapshot(&self) -> SnapshotDto {
        let snapshot = self.snapshot();
        logging::write(&format!("vault: {}", snapshot.vault.status));

        snapshot
    }

    fn update_vault(
        &self,
        action: &'static str,
        change: impl FnOnce(&mut Authenticator) -> Result<(), Refusal>,
    ) -> Result<SnapshotDto, ErrorCode> {
        logging::run(action, || {
            let (changed, damaged) = {
                let mut authenticator = self.authenticator();
                let changed = change(&mut authenticator);
                if changed.is_ok() {
                    self.note_vault_status(&authenticator.status());
                }

                (changed, authenticator.is_damaged())
            };

            if let Err(refusal) = changed {
                // ! The damage may have been found by this very attempt, and an error carries no snapshot.
                if damaged {
                    self.flows().accounts_changed();
                }

                return Err(refusal.log(action));
            }

            Ok(self.vault_snapshot())
        })
    }

    // ! A server is guessed at from the network, where only a wait stops
    // the guesses. The caller holds the vault, so they come one at a time.
    fn check_password<T>(
        &self,
        check: impl FnOnce() -> Result<T, AuthError>,
    ) -> Result<T, Refusal> {
        if self.policy() == VaultPolicy::Optional {
            return Ok(check()?);
        }
        if self.vault_password_wait().is_some() {
            return Err(ErrorCode::TooManyAttempts.into());
        }

        let checked = check();
        match &checked {
            Ok(_) => self.lock().vault_attempts.succeed(),
            Err(error) if error.code() == KitCode::WrongVaultPassword => {
                if let Some(wait) = self.lock().vault_attempts.fail() {
                    logging::write(&format!(
                        "action=check_vault_password status=refusing wait_seconds={}",
                        wait.as_secs()
                    ));
                }
            }
            Err(_) => {}
        }

        Ok(checked?)
    }

    pub fn vault_password_wait(&self) -> Option<Duration> {
        self.lock().vault_attempts.wait()
    }

    pub fn authenticator_unlock(&self, passphrase: Secret) -> Result<SnapshotDto, ErrorCode> {
        self.update_vault("authenticator_unlock", |authenticator| {
            self.check_password(|| authenticator.unlock(&passphrase).map(drop))
        })
    }

    pub fn authenticator_lock(&self) -> Result<SnapshotDto, ErrorCode> {
        self.update_vault("authenticator_lock", |authenticator| {
            Ok(authenticator.lock()?)
        })
    }

    pub fn authenticator_set_passphrase(
        &self,
        passphrase: Option<Secret>,
        current_password: Option<Secret>,
    ) -> Result<SnapshotDto, ErrorCode> {
        let passphrase = revealed(&passphrase);

        self.update_vault("authenticator_set_passphrase", |authenticator| {
            if self.policy() == VaultPolicy::Required {
                let passphrase = passphrase.ok_or(ErrorCode::VaultPasswordRequired)?;
                self.policy().check_new_password(passphrase)?;
            }

            self.check_password(|| {
                authenticator
                    .set_passphrase(passphrase, revealed(&current_password))
                    .map(drop)
            })
        })
    }

    // ! Not held back by wrong passwords, since it accepts none: the wait they caused ends with the old vault.
    pub fn authenticator_start_over(&self, passphrase: Secret) -> Result<SnapshotDto, ErrorCode> {
        self.update_vault("authenticator_start_over", |authenticator| {
            self.policy().check_new_password(&passphrase)?;
            authenticator.start_over(&passphrase)?;
            self.lock().vault_attempts.succeed();

            Ok(())
        })
    }
}
