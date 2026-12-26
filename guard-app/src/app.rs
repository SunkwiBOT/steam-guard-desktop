use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use guard_core::error_code::ErrorCode;
use guard_core::profile::ProfileStore;
use guard_core::APP;
use serde_json::Value;
use steam_kit::authenticator::{
    follow_steam_clock, AuthError, Authenticator, ClockMark, SteamGuardFlows, VaultStatus,
};
use steam_kit::error_code::ErrorCode as KitCode;
use steam_kit::steps::{StepGate, UpdateInstallGuard};
use steam_kit::storage::Opened;
use steam_kit::{events, logging};

use crate::attempts::PasswordAttempts;
use crate::host::Host;
use crate::picked::{PickedFiles, SessionId};
use crate::policy::VaultPolicy;
use crate::settings::{Settings, SettingsStore};

pub const DATABASE_FILE: &str = "steam-guard-desktop.db";
pub const LOG_FILE: &str = "steam-guard-desktop.log";
const LOCK_CHECK_INTERVAL: Duration = Duration::from_secs(15);

pub(crate) struct Inner {
    pub(crate) settings: SettingsStore,
    pub(crate) unlocked_at: Option<ClockMark>,
    pub(crate) vault_attempts: PasswordAttempts,
    // ! Tried again every few seconds: only a new reason to refuse the lock is worth a log line.
    lock_refusal: Option<KitCode>,
    account_names: BTreeMap<String, String>,
    pub(crate) picked: PickedFiles,
}

impl Inner {
    pub(crate) fn vault_lock_in_seconds(&self) -> Option<u64> {
        let interval = self.settings.data().vault_lock_interval.seconds()?;

        Some(interval.saturating_sub(self.unlocked_at?.elapsed().as_secs()))
    }

    fn vault_lock_overdue(&self) -> Option<Duration> {
        let interval = self.settings.data().vault_lock_interval.seconds()?;

        self.unlocked_at?
            .elapsed()
            .checked_sub(Duration::from_secs(interval))
    }
}

struct Shared {
    inner: Mutex<Inner>,
    // ! Own mutex, so a long network call never blocks the settings
    // or the tray. Code that needs both takes this one first.
    authenticator: Mutex<Authenticator>,
    profiles: ProfileStore,
    policy: VaultPolicy,
    host: Box<dyn Host>,
    snapshot_revision: AtomicU64,
    steps: StepGate,
    frontend_ready: AtomicBool,
    recovered_database: Option<String>,
}

impl SteamGuardFlows for Shared {
    fn authenticator(&self) -> MutexGuard<'_, Authenticator> {
        self.authenticator
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn vault(&self) -> Result<MutexGuard<'_, Authenticator>, AuthError> {
        let authenticator = self.authenticator();
        self.policy.require_password(&authenticator)?;
        Ok(authenticator)
    }

    fn steps(&self) -> &StepGate {
        &self.steps
    }

    fn accounts_changed(&self) {
        self.host.emit(events::ACCOUNTS_CHANGED, Value::Null);
    }
}

// ! Every operation blocks (disk, key derivation, Steam): call them from worker threads.
#[derive(Clone)]
pub struct GuardApp {
    shared: Arc<Shared>,
    pub(crate) session: Option<SessionId>,
}

impl GuardApp {
    pub fn new(opened: Opened, policy: VaultPolicy, host: impl Host) -> Self {
        let recovered_database = opened.backup_name();
        let database = opened.database;

        Self {
            shared: Arc::new(Shared {
                inner: Mutex::new(Inner {
                    settings: SettingsStore::load(database.clone(), policy),
                    unlocked_at: None,
                    vault_attempts: PasswordAttempts::default(),
                    lock_refusal: None,
                    account_names: BTreeMap::new(),
                    picked: PickedFiles::default(),
                }),
                authenticator: Mutex::new(Authenticator::new(database.clone(), APP)),
                profiles: ProfileStore::new(database),
                policy,
                host: Box::new(host),
                snapshot_revision: AtomicU64::new(0),
                steps: StepGate::default(),
                frontend_ready: AtomicBool::new(false),
                recovered_database,
            }),
            session: None,
        }
    }

    // ! It finds the files that session sent, and no other.
    pub(crate) fn seen_by(&self, session: SessionId) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
            session: Some(session),
        }
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Inner> {
        self.shared
            .inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn flows(&self) -> &impl SteamGuardFlows {
        &*self.shared
    }

    pub(crate) fn authenticator(&self) -> MutexGuard<'_, Authenticator> {
        self.shared.authenticator()
    }

    // ! The way in for whatever reads or stores a secret:
    // it refuses while the policy still wants a password.
    pub(crate) fn vault(&self) -> Result<MutexGuard<'_, Authenticator>, AuthError> {
        self.shared.vault()
    }

    pub(crate) fn open_vault(&self) -> Result<MutexGuard<'_, Authenticator>, ErrorCode> {
        let vault = self.vault().map_err(|error| error.code())?;
        if vault.is_locked() {
            return Err(ErrorCode::VaultLocked);
        }
        Ok(vault)
    }

    pub(crate) fn policy(&self) -> VaultPolicy {
        self.shared.policy
    }

    // ! The name of the damaged file a new, empty database took the place of at this start.
    pub fn recovered_database(&self) -> Option<&str> {
        self.shared.recovered_database.as_deref()
    }

    pub(crate) fn profiles(&self) -> &ProfileStore {
        &self.shared.profiles
    }

    pub(crate) fn emit(&self, event: &str, payload: Value) {
        self.shared.host.emit(event, payload);
    }

    pub fn begin_update_install(&self) -> Result<UpdateInstallGuard<'_>, ErrorCode> {
        let install = self.shared.steps.begin_update_install()?;
        match self.exit_blocker() {
            Some(reason) => Err(reason),
            None => Ok(install),
        }
    }

    pub fn exit_blocker(&self) -> Option<ErrorCode> {
        if self.shared.steps.any() {
            return Some(ErrorCode::LinkInFlight);
        }

        let saved = self.authenticator().save_unsaved_changes();
        saved
            .err()
            .map(|error| logging::auth_error("save_unsaved_changes", &error).into())
    }

    pub fn shutdown(&self) {
        self.shared.steps.close();

        let mut authenticator = self.authenticator();
        let closed = if authenticator.status().encrypted {
            authenticator.lock()
        } else {
            authenticator.save_unsaved_changes()
        };

        match closed {
            Ok(()) => logging::write("action=shutdown status=succeeded"),
            Err(error) => {
                logging::auth_error("shutdown", &error);
            }
        }
    }

    pub fn update_settings(&self, change: impl FnOnce(&mut Settings)) -> Result<(), ErrorCode> {
        self.lock().settings.update(change)
    }

    pub fn settings(&self) -> Settings {
        self.lock().settings.data().clone()
    }

    pub(crate) fn next_snapshot_revision(&self) -> u64 {
        self.shared
            .snapshot_revision
            .fetch_add(1, Ordering::Relaxed)
            + 1
    }

    // ! Called while the vault is still held, so a lock and an unlock are noted
    // in the order they happened. A vault that was open already keeps its time.
    pub(crate) fn note_vault_status(&self, status: &VaultStatus) {
        let mut inner = self.lock();
        inner.unlocked_at = (status.encrypted && !status.locked)
            .then(|| inner.unlocked_at.unwrap_or_else(ClockMark::now));
        inner.lock_refusal = None;

        if status.locked {
            inner.picked.forget_uploads();
            inner.account_names.clear();
        }
    }

    pub(crate) fn lock_vault_if_due(&self) -> bool {
        let Some(overdue) = self.lock().vault_lock_overdue() else {
            return false;
        };

        let mut authenticator = self.authenticator();
        if let Err(error) = authenticator.lock_automatically(overdue) {
            let refusal = Some(error.code());
            let known = std::mem::replace(&mut self.lock().lock_refusal, refusal);
            if known != refusal {
                logging::auth_error("lock_vault", &error);
            }
            return false;
        }

        self.note_vault_status(&authenticator.status());
        logging::write("action=lock_vault status=locked reason=interval_elapsed");
        true
    }

    // ! Weak: a thread that kept the application would keep its database locked.
    pub fn start_vault_lock_loop(&self) {
        let shared: Weak<Shared> = Arc::downgrade(&self.shared);

        std::thread::spawn(move || loop {
            std::thread::sleep(LOCK_CHECK_INTERVAL);
            let Some(shared) = shared.upgrade() else {
                return;
            };
            let app = Self {
                shared,
                session: None,
            };

            if app.lock_vault_if_due() {
                app.emit(events::VAULT_LOCKED, Value::Null);
            }
        });
    }

    // ! Called by the page once it listens, so nothing these start can report before.
    pub fn frontend_ready(&self) {
        if !self.shared.frontend_ready.swap(true, Ordering::SeqCst) {
            self.fetch_missing_profiles();
            self.start_clock_offset_loop();
        }
    }

    fn start_clock_offset_loop(&self) {
        let app = self.clone();

        std::thread::spawn(move || {
            follow_steam_clock(app.flows(), |event, offset| app.emit(event, offset.into()))
        });
    }

    pub(crate) fn remember_account_name(&self, steam_id: &str, account_name: &str) {
        if !account_name.is_empty() {
            self.lock()
                .account_names
                .insert(steam_id.to_string(), account_name.to_string());
        }
    }

    pub(crate) fn account_name(&self, steam_id: &str) -> Option<String> {
        self.lock().account_names.get(steam_id).cloned()
    }
}
