use guard_app::server::{BackupFile, CommandError, ServerApp};
use guard_app::{PickKind, SessionId};
use guard_core::error_code::ErrorCode;
use serde_json::Value;

// ! Every call blocks, on a worker thread, and goes on to
// its end even when the browser that asked for it leaves.
pub trait CommandHost: Send + Sync + 'static {
    fn command(
        &self,
        session: SessionId,
        name: &str,
        arguments: Value,
    ) -> Result<Value, CommandError>;

    fn upload_limit(kind: PickKind) -> usize;

    fn upload(
        &self,
        session: SessionId,
        kind: PickKind,
        name: String,
        content: Vec<u8>,
        manifest: Option<Vec<u8>>,
    ) -> Result<(), ErrorCode>;

    fn forget_session(&self, session: SessionId);

    fn export_backup(&self, arguments: Value) -> Result<BackupFile, CommandError>;

    fn shutdown(&self);
}

impl CommandHost for ServerApp {
    fn command(
        &self,
        session: SessionId,
        name: &str,
        arguments: Value,
    ) -> Result<Value, CommandError> {
        self.command(session, name, arguments)
    }

    fn upload_limit(kind: PickKind) -> usize {
        guard_app::upload_limit(kind)
    }

    fn upload(
        &self,
        session: SessionId,
        kind: PickKind,
        name: String,
        content: Vec<u8>,
        manifest: Option<Vec<u8>>,
    ) -> Result<(), ErrorCode> {
        self.upload(session, kind, name, content, manifest)
    }

    fn forget_session(&self, session: SessionId) {
        self.forget_session(session);
    }

    fn export_backup(&self, arguments: Value) -> Result<BackupFile, CommandError> {
        self.export_backup(arguments)
    }

    fn shutdown(&self) {
        self.shutdown();
    }
}
