use serde_json::Value;

pub const STATE_CHANGED: &str = "state-changed";

// ! Called from worker threads.
pub trait Host: Send + Sync + 'static {
    fn emit(&self, event: &str, payload: Value);
}
