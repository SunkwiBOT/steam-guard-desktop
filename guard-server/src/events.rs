use axum::extract::ws::Utf8Bytes;
use guard_app::Host;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::broadcast;

// ! A page that falls this many events behind is disconnected, and reads everything again once
// it is back.
const CAPACITY: usize = 64;

#[derive(Serialize)]
struct Event<'a> {
    event: &'a str,
    payload: Value,
}

#[derive(Clone)]
pub struct Events(broadcast::Sender<Utf8Bytes>);

impl Default for Events {
    fn default() -> Self {
        Self(broadcast::Sender::new(CAPACITY))
    }
}

impl Host for Events {
    fn emit(&self, event: &str, payload: Value) {
        let text = serde_json::to_string(&Event { event, payload })
            .expect("a name and a JSON value always serialise");

        // ! An error only means that no page is open.
        let _ = self.0.send(text.into());
    }
}

impl Events {
    pub(crate) fn subscribe(&self) -> broadcast::Receiver<Utf8Bytes> {
        self.0.subscribe()
    }
}
