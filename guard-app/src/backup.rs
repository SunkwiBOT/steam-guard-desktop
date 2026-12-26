use std::path::Path;

use guard_core::error_code::ErrorCode;
use steam_kit::authenticator::{BackupExport, BackupImport};
use steam_kit::logging::{self, auth_error};
use steam_kit::secret::{revealed, Secret};

use crate::app::GuardApp;
use crate::dto::BackupImportDto;
use crate::picked::{PickKind, PickedFile};

const EXPORT_ACTION: &str = "steam_guard_export_backup";

impl GuardApp {
    pub fn export_backup_to(
        &self,
        path: &Path,
        steam_id: Option<&str>,
        password: Option<Secret>,
    ) -> Result<usize, ErrorCode> {
        logging::run(EXPORT_ACTION, || {
            let exported = self.vault().and_then(|vault| {
                self.policy().check_backup_password(revealed(&password))?;
                vault.export_backup(path, steam_id, revealed(&password))
            });

            exported.map_err(|error| auth_error(EXPORT_ACTION, &error).into())
        })
    }

    pub fn export_backup_content(
        &self,
        steam_id: Option<&str>,
        password: Option<Secret>,
    ) -> Result<BackupExport, ErrorCode> {
        logging::run(EXPORT_ACTION, || {
            let exported = self.vault().and_then(|vault| {
                self.policy().check_backup_password(revealed(&password))?;
                vault.export_backup_content(steam_id, revealed(&password))
            });

            exported.map_err(|error| auth_error(EXPORT_ACTION, &error).into())
        })
    }

    pub fn steam_guard_import_backup(
        &self,
        password: Option<Secret>,
    ) -> Result<BackupImportDto, ErrorCode> {
        const ACTION: &str = "steam_guard_import_backup";
        let picked = self.picked(PickKind::Backup)?;

        logging::run(ACTION, || {
            let BackupImport { imported, skipped } = self
                .vault()
                .and_then(|mut vault| match &*picked {
                    PickedFile::OnDisk(path) => vault.import_backup(path, revealed(&password)),
                    PickedFile::Uploaded { content, .. } => {
                        vault.import_backup_content(content, revealed(&password))
                    }
                })
                .map_err(|error| auth_error(ACTION, &error))?;

            self.steam_guard_clear_picked_file(PickKind::Backup);
            if imported > 0 {
                self.fetch_missing_profiles();
            }

            Ok(BackupImportDto {
                imported,
                skipped,
                snapshot: self.vault_snapshot(),
            })
        })
    }
}
