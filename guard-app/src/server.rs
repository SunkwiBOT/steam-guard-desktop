use std::path::Path;
use std::time::Duration;

use guard_core::error_code::ErrorCode;
use guard_core::schema::SCHEMA;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use steam_kit::authenticator::{
    backup_file_name, CodeInfo, ConfirmationItem, GuardKind, LinkStart, LoginBegin, LoginResult,
};
use steam_kit::error::StorageError;
use steam_kit::locale::Language;
use steam_kit::logging::{self, LogSnapshot};
use steam_kit::preferences::{SearchScope, VaultLockInterval};
use steam_kit::secret::Secret;
use steam_kit::storage::Database;
use steam_kit::util::ensure_app_private_dir;
use zeroize::Zeroizing;

use crate::app::{GuardApp, DATABASE_FILE, LOG_FILE};
use crate::dto::{AppInfoDto, BackupImportDto, CreatedFolderDto, SettingsDto, SnapshotDto};
use crate::host::{Host, STATE_CHANGED};
use crate::picked::{PickKind, SessionId};
use crate::policy::VaultPolicy;
use crate::preferences::app_info;

const LOG_FOLDER: &str = "logs";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    UnknownCommand,
    InvalidArguments,
    LockedOut { retry_after: Duration },
    Failed(ErrorCode),
}

impl From<ErrorCode> for CommandError {
    fn from(code: ErrorCode) -> Self {
        Self::Failed(code)
    }
}

pub struct BackupFile {
    pub file_name: String,
    pub content: Zeroizing<Vec<u8>>,
    pub accounts: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExportArguments {
    steam_id: Option<String>,
    password: Option<Secret>,
}

pub struct ServerApp {
    guard: GuardApp,
}

// ! The parser's own message is dropped: it can quote a password.
fn read_arguments<T: DeserializeOwned>(arguments: Value) -> Result<T, CommandError> {
    serde_json::from_value(arguments).map_err(|_| CommandError::InvalidArguments)
}

fn answer<T: Serialize>(result: Result<T, ErrorCode>) -> Result<Value, CommandError> {
    serde_json::to_value(result?).map_err(|_| CommandError::Failed(ErrorCode::UnknownError))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Audience {
    Caller,
    EveryPage,
}

// ! Without the path: the page cannot open a folder of the server.
fn logs_for_page(previous: bool) -> Result<LogSnapshot, ErrorCode> {
    Ok(LogSnapshot {
        path: String::new(),
        ..logging::logs_snapshot(previous)?
    })
}

macro_rules! server_commands {
    ($app:ident; $($audience:ident $name:ident { $($argument:ident: $type:ty),* } -> $result:ty => $run:expr,)+) => {
        impl ServerApp {
            // ! The only commands a browser can reach.
            pub const COMMANDS: &'static [&'static str] = &[$(stringify!($name)),+];

            fn run(
                &self,
                session: SessionId,
                name: &str,
                arguments: Value,
            ) -> Result<(Audience, Value), CommandError> {
                let $app = &self.guard.seen_by(session);

                match name {
                    $(stringify!($name) => {
                        #[derive(Deserialize)]
                        #[serde(rename_all = "camelCase", deny_unknown_fields)]
                        struct Arguments {
                            $($argument: $type,)*
                        }

                        let Arguments { $($argument),* } = read_arguments(arguments)?;
                        Ok((Audience::$audience, answer::<$result>($run)?))
                    })+
                    _ => Err(CommandError::UnknownCommand),
                }
            }
        }
    };
}

server_commands! {
    app;
    Caller snapshot {} -> SnapshotDto => Ok(app.snapshot()),
    Caller refresh {} -> SnapshotDto => Ok(app.refresh()),
    Caller app_info {} -> AppInfoDto => Ok(app_info()),
    Caller default_settings {} -> SettingsDto => Ok(app.default_settings()),
    Caller frontend_ready {} -> () => {
        app.frontend_ready();
        Ok(())
    },
    EveryPage set_language { language: Language } -> SnapshotDto => app.set_language(language),
    EveryPage set_vault_lock_interval { interval: VaultLockInterval } -> SnapshotDto => {
        app.set_vault_lock_interval(interval)
    },
    EveryPage set_show_account_names { visible: bool } -> SnapshotDto => app.set_show_account_names(visible),
    EveryPage set_steam_ids_visible { visible: bool } -> SnapshotDto => app.set_steam_ids_visible(visible),
    EveryPage set_blur_codes { enabled: bool } -> SnapshotDto => app.set_blur_codes(enabled),
    EveryPage set_search_scope { scope: SearchScope } -> SnapshotDto => app.set_search_scope(scope),
    EveryPage create_folder { name: String, color: Option<String>, icon: Option<String> } -> CreatedFolderDto => {
        app.create_folder(&name, color.as_deref(), icon.as_deref())
    },
    EveryPage update_folder {
        id: String,
        name: String,
        color: Option<String>,
        icon: Option<String>
    } -> SnapshotDto => app.update_folder(&id, &name, color.as_deref(), icon.as_deref()),
    EveryPage delete_folder { id: String } -> SnapshotDto => app.delete_folder(&id),
    EveryPage assign_folder { steam_id: String, folder_id: Option<String> } -> SnapshotDto => {
        app.assign_folder(&steam_id, folder_id.as_deref())
    },
    EveryPage set_account_color { steam_id: String, color: Option<String> } -> SnapshotDto => {
        app.set_account_color(&steam_id, color.as_deref())
    },
    EveryPage set_folder_color { id: String, color: Option<String> } -> SnapshotDto => {
        app.set_folder_color(&id, color.as_deref())
    },
    EveryPage set_folder_icon { id: String, icon: Option<String> } -> SnapshotDto => {
        app.set_folder_icon(&id, icon.as_deref())
    },
    Caller logs_snapshot { previous: bool } -> LogSnapshot => logs_for_page(previous),
    Caller log_frontend_error { context: String, message: String } -> () => {
        logging::frontend_error(&context, &message);
        Ok(())
    },
    EveryPage profile_refresh { steam_id: String } -> SnapshotDto => app.profile_refresh(&steam_id),
    EveryPage authenticator_unlock { passphrase: Secret } -> SnapshotDto => app.authenticator_unlock(passphrase),
    EveryPage authenticator_lock {} -> SnapshotDto => app.authenticator_lock(),
    EveryPage authenticator_set_passphrase {
        passphrase: Option<Secret>,
        current_password: Option<Secret>
    } -> SnapshotDto => app.authenticator_set_passphrase(passphrase, current_password),
    EveryPage authenticator_start_over { passphrase: Secret } -> SnapshotDto => {
        app.authenticator_start_over(passphrase)
    },
    Caller steam_guard_code { steam_id: String } -> CodeInfo => app.steam_guard_code(&steam_id),
    Caller steam_guard_revocation_code { steam_id: String } -> String => {
        app.steam_guard_revocation_code(&steam_id)
    },
    Caller account_login_name { steam_id: String } -> String => app.account_login_name(&steam_id),
    Caller steam_guard_clear_picked_file { kind: PickKind } -> () => {
        app.steam_guard_clear_picked_file(kind);
        Ok(())
    },
    EveryPage steam_guard_import { passkey: Option<Secret> } -> SnapshotDto => app.steam_guard_import(passkey),
    EveryPage steam_guard_import_backup { password: Option<Secret> } -> BackupImportDto => {
        app.steam_guard_import_backup(password)
    },
    Caller steam_guard_confirmations { steam_id: String } -> Vec<ConfirmationItem> => app.steam_guard_confirmations(&steam_id),
    Caller steam_guard_confirmation_action {
        steam_id: String,
        id: String,
        nonce: String,
        accept: bool
    } -> () => app.steam_guard_confirmation_action(&steam_id, &id, &nonce, accept),
    EveryPage steam_guard_remove { steam_id: String, revocation_code: Option<Secret> } -> SnapshotDto => {
        app.steam_guard_remove(&steam_id, revocation_code)
    },
    EveryPage steam_guard_forget { steam_id: String } -> SnapshotDto => app.steam_guard_forget(&steam_id),
    Caller steam_guard_login_password {
        steam_id: Option<String>,
        account_name: Option<String>,
        password: Secret
    } -> LoginBegin => app.steam_guard_login_password(steam_id.as_deref(), account_name, password),
    EveryPage steam_guard_login_finish {
        session_id: String,
        guard_kind: Option<GuardKind>,
        code: Option<Secret>
    } -> LoginResult => app.steam_guard_login_finish(&session_id, guard_kind, code),
    Caller steam_guard_login_cancel { session_id: String } -> () => {
        app.steam_guard_login_cancel(&session_id);
        Ok(())
    },
    Caller steam_guard_link_start { steam_id: String } -> LinkStart => app.steam_guard_link_start(&steam_id),
    EveryPage steam_guard_link_finalize { session_id: String, confirm_code: Secret } -> SnapshotDto => {
        app.steam_guard_link_finalize(&session_id, confirm_code)
    },
    Caller steam_guard_link_transfer_start { session_id: String } -> () => {
        app.steam_guard_link_transfer_start(&session_id)
    },
    EveryPage steam_guard_link_transfer_finish { session_id: String, sms_code: Secret } -> SnapshotDto => {
        app.steam_guard_link_transfer_finish(&session_id, sms_code)
    },
    Caller steam_guard_link_revoke { session_id: String, revocation_code: Secret } -> () => {
        app.steam_guard_link_revoke(&session_id, revocation_code)
    },
    Caller steam_guard_link_cancel { session_id: String } -> () => {
        app.steam_guard_link_cancel(&session_id);
        Ok(())
    },
}

impl ServerApp {
    pub fn open(data_dir: &Path, host: impl Host) -> Result<Self, StorageError> {
        logging::mirror_to_stderr();

        let left_open = ensure_app_private_dir(data_dir)
            .map_err(|error| StorageError::io("create_data_folder", error))?;
        logging::init(&data_dir.join(LOG_FOLDER), LOG_FILE);
        if let Some(error) = left_open {
            logging::folder_left_open(&error);
        }

        let opened = Database::open(&data_dir.join(DATABASE_FILE), &SCHEMA)?;
        let guard = GuardApp::new(opened, VaultPolicy::Required, host);
        guard.start_vault_lock_loop();

        Ok(Self { guard })
    }

    pub fn command(
        &self,
        session: SessionId,
        name: &str,
        arguments: Value,
    ) -> Result<Value, CommandError> {
        let (audience, answer) =
            self.run(session, name, arguments)
                .map_err(|error| match error {
                    CommandError::Failed(ErrorCode::TooManyAttempts) => CommandError::LockedOut {
                        retry_after: self.guard.vault_password_wait().unwrap_or_default(),
                    },
                    error => error,
                })?;

        if audience == Audience::EveryPage {
            self.guard.emit(STATE_CHANGED, Value::Null);
        }
        Ok(answer)
    }

    pub fn upload(
        &self,
        session: SessionId,
        kind: PickKind,
        name: String,
        content: Vec<u8>,
        manifest: Option<Vec<u8>>,
    ) -> Result<(), ErrorCode> {
        self.guard
            .seen_by(session)
            .pick_upload(kind, name, content, manifest)
    }

    pub fn forget_session(&self, session: SessionId) {
        self.guard.forget_session(session);
    }

    pub fn export_backup(&self, arguments: Value) -> Result<BackupFile, CommandError> {
        let ExportArguments { steam_id, password } = read_arguments(arguments)?;
        let mut backup = self
            .guard
            .export_backup_content(steam_id.as_deref(), password)?;

        Ok(BackupFile {
            file_name: backup_file_name(),
            content: Zeroizing::new(std::mem::take(&mut *backup.content).into_bytes()),
            accounts: backup.count,
        })
    }

    pub fn shutdown(&self) {
        self.guard.shutdown();
    }
}
