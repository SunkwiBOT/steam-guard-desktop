use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{LinkStart, SteamGuardFlows, StoredAuthenticator};
use steam_kit::logging;
use steam_kit::secret::Secret;

use crate::app::GuardApp;
use crate::dto::SnapshotDto;

impl GuardApp {
    pub fn steam_guard_link_start(&self, steam_id: &str) -> Result<LinkStart, ErrorCode> {
        const ACTION: &str = "steam_guard_link_start";

        logging::run(ACTION, || {
            let known_name = self.account_name(steam_id);
            let started = self.flows().start_link(ACTION, steam_id, |vault| {
                vault
                    .account_name(steam_id)
                    .ok()
                    .or(known_name)
                    .unwrap_or_else(|| steam_id.to_string())
            })?;

            self.fetch_profiles(vec![steam_id.to_string()]);
            Ok(started)
        })
    }

    fn show_linked(&self, stored: StoredAuthenticator) -> SnapshotDto {
        self.remember_account_name(&stored.steam_id, &stored.account_name);
        self.fetch_profiles(vec![stored.steam_id]);

        self.vault_snapshot()
    }

    pub fn steam_guard_link_finalize(
        &self,
        session_id: &str,
        confirm_code: Secret,
    ) -> Result<SnapshotDto, ErrorCode> {
        const ACTION: &str = "steam_guard_link_finalize";

        logging::run(ACTION, || {
            let stored = self
                .flows()
                .finalize_link(ACTION, session_id, &confirm_code)?;
            Ok(self.show_linked(stored))
        })
    }

    pub fn steam_guard_link_transfer_start(&self, session_id: &str) -> Result<(), ErrorCode> {
        const ACTION: &str = "steam_guard_link_transfer_start";

        logging::run(ACTION, || {
            Ok(self.flows().start_transfer(ACTION, session_id)?)
        })
    }

    pub fn steam_guard_link_transfer_finish(
        &self,
        session_id: &str,
        sms_code: Secret,
    ) -> Result<SnapshotDto, ErrorCode> {
        const ACTION: &str = "steam_guard_link_transfer_finish";

        logging::run(ACTION, || {
            let stored = self
                .flows()
                .finish_transfer(ACTION, session_id, &sms_code)?;
            Ok(self.show_linked(stored))
        })
    }

    pub fn steam_guard_link_revoke(
        &self,
        session_id: &str,
        revocation_code: Secret,
    ) -> Result<(), ErrorCode> {
        const ACTION: &str = "steam_guard_link_revoke";

        logging::run(ACTION, || {
            Ok(self
                .flows()
                .revoke_link(ACTION, session_id, &revocation_code)?)
        })
    }

    pub fn steam_guard_link_cancel(&self, session_id: &str) {
        logging::write("action=steam_guard_link_cancel status=cancelled");
        self.authenticator().cancel_session(session_id);
    }
}
