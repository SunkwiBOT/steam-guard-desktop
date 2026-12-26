use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{AuthError, Authenticator};
use steam_kit::error_code::ErrorCode as KitCode;
use steam_kit::preferences::VaultLockInterval;

use crate::settings::Settings;

pub const SERVER_PASSWORD_MIN_CHARS: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultPolicy {
    Optional,
    Required,
}

impl VaultPolicy {
    pub fn default_settings(self) -> Settings {
        let settings = Settings::default();

        match self {
            Self::Optional => settings,
            Self::Required => Settings {
                vault_lock_interval: VaultLockInterval::FifteenMinutes,
                ..settings
            },
        }
    }

    pub(crate) fn accepts(self, settings: &Settings) -> bool {
        self == Self::Optional || settings.vault_lock_interval.seconds().is_some()
    }

    // ! A damaged vault counts as unprotected: only a new password replaces it.
    pub(crate) fn needs_password(self, authenticator: &Authenticator) -> bool {
        if self == Self::Optional {
            return false;
        }
        let status = authenticator.status();

        authenticator.is_damaged() || (!status.encrypted && status.error.is_none())
    }

    // ! Only for a new password: one already in use must open its vault whatever its length.
    pub(crate) fn check_new_password(self, password: &str) -> Result<(), ErrorCode> {
        if self == Self::Optional {
            return Ok(());
        }
        if password.trim().is_empty() {
            return Err(ErrorCode::VaultPasswordRequired);
        }
        if password.chars().count() < SERVER_PASSWORD_MIN_CHARS {
            return Err(ErrorCode::VaultPasswordTooShort);
        }
        Ok(())
    }

    // ! A backup leaves a server over the network, where nothing else may protect it.
    pub(crate) fn check_backup_password(self, password: Option<&str>) -> Result<(), AuthError> {
        if self == Self::Required && password.is_none() {
            return Err(KitCode::BackupPasswordRequired.into());
        }
        Ok(())
    }

    pub(crate) fn require_password(self, authenticator: &Authenticator) -> Result<(), AuthError> {
        if self.needs_password(authenticator) {
            return Err(KitCode::VaultPasswordRequired.into());
        }
        Ok(())
    }
}
