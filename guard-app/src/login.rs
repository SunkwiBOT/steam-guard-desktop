use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{GuardKind, LoginBegin, LoginResult, SteamGuardFlows};
use steam_kit::logging;
use steam_kit::secret::{revealed, Secret};

use crate::app::GuardApp;

impl GuardApp {
    pub fn steam_guard_login_password(
        &self,
        steam_id: Option<&str>,
        account_name: Option<String>,
        password: Secret,
    ) -> Result<LoginBegin, ErrorCode> {
        const ACTION: &str = "steam_guard_login_password";

        logging::run(ACTION, || {
            let account_name = match steam_id {
                Some(steam_id) => self.login_name(steam_id)?,
                None => account_name.ok_or(ErrorCode::AuthenticatorMissing)?,
            };

            Ok(self
                .flows()
                .sign_in_with_password(ACTION, &account_name, &password)?)
        })
    }

    pub fn steam_guard_login_finish(
        &self,
        session_id: &str,
        guard_kind: Option<GuardKind>,
        code: Option<Secret>,
    ) -> Result<LoginResult, ErrorCode> {
        const ACTION: &str = "steam_guard_login_finish";

        logging::run(ACTION, || {
            let result = self.flows().finish_sign_in(
                ACTION,
                session_id,
                guard_kind,
                revealed(&code),
                |_, account_name| Ok(account_name.to_owned()),
            )?;

            self.remember_account_name(&result.steam_id, &result.account_name);
            if result.stored {
                self.fetch_profiles(vec![result.steam_id.clone()]);
            }
            Ok(result)
        })
    }

    pub fn steam_guard_login_cancel(&self, session_id: &str) {
        logging::write("action=steam_guard_login_cancel status=cancelled");
        self.authenticator().cancel_session(session_id);
    }
}
