use std::path::PathBuf;
use std::sync::Arc;

use guard_core::error_code::ErrorCode;
use serde::Deserialize;
use steam_kit::authenticator::{MAX_BACKUP_BYTES, MAX_MAFILE_BYTES};
use ts_rs::TS;
use zeroize::Zeroizing;

use crate::app::GuardApp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export_to = "PickKind.ts", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum PickKind {
    Mafile,
    Backup,
}

pub const fn upload_limit(kind: PickKind) -> usize {
    match kind {
        PickKind::Mafile => MAX_MAFILE_BYTES as usize,
        PickKind::Backup => MAX_BACKUP_BYTES as usize,
    }
}

// ! For every session together: the oldest file makes way for a new one.
const UPLOADS_MAX_BYTES: usize = 2 * upload_limit(PickKind::Backup);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionId(pub [u8; 32]);

// ! The import commands read this and never a path from the
// page: a script there must not open an arbitrary file.
pub(crate) enum PickedFile {
    OnDisk(PathBuf),
    // ! Holds secrets, so it does not outlive the unlocked vault it was sent for.
    Uploaded {
        name: String,
        content: Zeroizing<Vec<u8>>,
        manifest: Option<Zeroizing<Vec<u8>>>,
    },
}

impl PickedFile {
    fn is_uploaded(&self) -> bool {
        matches!(self, Self::Uploaded { .. })
    }

    fn uploaded_bytes(&self) -> usize {
        match self {
            Self::OnDisk(_) => 0,
            Self::Uploaded {
                content, manifest, ..
            } => content.len() + manifest.as_ref().map_or(0, |manifest| manifest.len()),
        }
    }
}

struct Picked {
    session: Option<SessionId>,
    kind: PickKind,
    file: Arc<PickedFile>,
}

// ! Oldest first.
#[derive(Default)]
pub(crate) struct PickedFiles(Vec<Picked>);

impl PickedFiles {
    fn keep(&mut self, session: Option<SessionId>, kind: PickKind, file: PickedFile) {
        self.clear(session, kind);
        self.0.push(Picked {
            session,
            kind,
            file: Arc::new(file),
        });

        let mut bytes = 0;
        let over_limit = self.0.iter().rposition(|picked| {
            bytes += picked.file.uploaded_bytes();
            bytes > UPLOADS_MAX_BYTES
        });
        if let Some(last) = over_limit {
            self.0.drain(..=last);
        }
    }

    fn get(&self, session: Option<SessionId>, kind: PickKind) -> Option<Arc<PickedFile>> {
        self.0
            .iter()
            .find(|picked| (picked.session, picked.kind) == (session, kind))
            .map(|picked| Arc::clone(&picked.file))
    }

    fn clear(&mut self, session: Option<SessionId>, kind: PickKind) {
        self.0
            .retain(|picked| (picked.session, picked.kind) != (session, kind));
    }

    fn forget_session(&mut self, session: SessionId) {
        self.0.retain(|picked| picked.session != Some(session));
    }

    pub(crate) fn forget_uploads(&mut self) {
        self.0.retain(|picked| !picked.file.is_uploaded());
    }
}

impl GuardApp {
    pub fn pick_path(&self, kind: PickKind, path: PathBuf) {
        self.lock()
            .picked
            .keep(self.session, kind, PickedFile::OnDisk(path));
    }

    pub fn pick_upload(
        &self,
        kind: PickKind,
        name: String,
        content: Vec<u8>,
        manifest: Option<Vec<u8>>,
    ) -> Result<(), ErrorCode> {
        let file = PickedFile::Uploaded {
            name,
            content: Zeroizing::new(content),
            manifest: manifest.map(Zeroizing::new),
        };

        // ! Held until the file is stored, so a lock cannot slip in between and leave it behind.
        let _vault = self.open_vault()?;

        self.lock().picked.keep(self.session, kind, file);
        Ok(())
    }

    pub fn steam_guard_clear_picked_file(&self, kind: PickKind) {
        self.lock().picked.clear(self.session, kind);
    }

    pub(crate) fn forget_session(&self, session: SessionId) {
        self.lock().picked.forget_session(session);
    }

    // ! Read, not taken: a failed import must leave the file in place for the retry.
    pub(crate) fn picked(&self, kind: PickKind) -> Result<Arc<PickedFile>, ErrorCode> {
        self.policy()
            .require_password(&self.authenticator())
            .map_err(|error| error.code())?;

        self.lock()
            .picked
            .get(self.session, kind)
            .ok_or(ErrorCode::IoError)
    }
}
