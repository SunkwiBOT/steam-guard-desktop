use guard_core::error_code::ErrorCode;
use serde_json::Value;
use steam_kit::authenticator::Authenticator;
use steam_kit::logging;

use crate::app::GuardApp;
use crate::dto::SnapshotDto;
use crate::host::STATE_CHANGED;

fn listed_ids(authenticator: &Authenticator) -> Vec<String> {
    [authenticator.configured_ids(), authenticator.pending_ids()].concat()
}

pub(crate) fn is_listed(authenticator: &Authenticator, steam_id: &str) -> bool {
    listed_ids(authenticator).iter().any(|id| id == steam_id)
}

impl GuardApp {
    fn fetch_and_store(&self, steam_id: &str) -> Result<bool, ErrorCode> {
        let numeric: u64 = steam_id.parse().map_err(|_| ErrorCode::InvalidSteamId)?;
        if !is_listed(&self.authenticator(), steam_id) {
            return Ok(false);
        }

        let fetched =
            guard_core::profile::fetch(numeric).map_err(|_| ErrorCode::ProfileUnavailable)?;

        // ! Held during the save, so a removal cannot slip between the check and the write.
        let authenticator = self.authenticator();
        if !is_listed(&authenticator, steam_id) {
            return Ok(false);
        }
        self.profiles()
            .put(&fetched)
            .map_err(|error| error.code())?;
        Ok(true)
    }

    // ! One after another: a large import must not send Steam all its requests at once.
    pub(crate) fn fetch_profiles(&self, steam_ids: Vec<String>) {
        let app = self.clone();

        std::thread::spawn(move || {
            for steam_id in steam_ids {
                match app.fetch_and_store(&steam_id) {
                    Ok(true) => {
                        logging::write("action=profile_fetch status=succeeded");
                        app.emit(STATE_CHANGED, Value::Null);
                    }
                    Ok(false) => {}
                    Err(error) => {
                        logging::write(&format!("action=profile_fetch status=failed error={error}"))
                    }
                }
            }
        });
    }

    pub(crate) fn fetch_missing_profiles(&self) {
        let ids = listed_ids(&self.authenticator());
        let missing: Vec<String> = ids
            .into_iter()
            .filter(|steam_id| {
                steam_id
                    .parse()
                    .is_ok_and(|numeric| matches!(self.profiles().get(numeric), Ok(None)))
            })
            .collect();

        if !missing.is_empty() {
            self.fetch_profiles(missing);
        }
    }

    pub fn profile_refresh(&self, steam_id: &str) -> Result<SnapshotDto, ErrorCode> {
        logging::run("profile_refresh", || {
            self.fetch_and_store(steam_id)?;
            Ok(self.snapshot())
        })
    }
}
