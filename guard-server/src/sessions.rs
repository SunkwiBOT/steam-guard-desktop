use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use guard_app::SessionId;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

const MAX_SESSIONS: usize = 50;
const RANDOM_BYTES: usize = 32;
// ! The cookie's `Max-Age`, enforced here too: a stolen cookie dies with it.
pub const SESSION_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
// ! Home Assistant vouches for each request on its own: an open event channel comes back
// through it this often, or stays closed for a user it signed out since.
const INGRESS_LEASE: Duration = Duration::from_secs(5 * 60);

#[derive(Clone)]
pub struct Lease {
    session: SessionId,
    expires_at: Instant,
    revoked: CancellationToken,
}

impl Lease {
    pub fn session(&self) -> SessionId {
        self.session
    }

    pub fn revoke(&self) {
        self.revoked.cancel();
    }

    pub fn is_revoked(&self) -> bool {
        self.revoked.is_cancelled()
    }

    pub async fn ended(&self) {
        tokio::select! {
            () = self.revoked.cancelled() => {}
            () = tokio::time::sleep_until(self.expires_at) => {}
        }
    }

    fn alive(&self, now: Instant) -> bool {
        now < self.expires_at
    }
}

pub struct Sessions {
    entries: Mutex<Vec<Lease>>,
    closing: CancellationToken,
    run: String,
}

impl Default for Sessions {
    fn default() -> Self {
        Self {
            entries: Mutex::default(),
            closing: CancellationToken::new(),
            run: random(),
        }
    }
}

fn random() -> String {
    let mut raw = [0u8; RANDOM_BYTES];
    rand::fill(&mut raw);

    URL_SAFE_NO_PAD.encode(raw)
}

// ! The cookie holds the random value, the server only its digest.
pub fn session_id(session: &str) -> SessionId {
    SessionId(Sha256::digest(session.as_bytes()).into())
}

fn same(session: SessionId, wanted: SessionId) -> bool {
    session.0.ct_eq(&wanted.0).into()
}

impl Sessions {
    pub fn run(&self) -> &str {
        &self.run
    }

    pub fn create(&self) -> (String, Lease) {
        let cookie = random();
        let now = Instant::now();
        let lease = self.lease(session_id(&cookie), now + SESSION_MAX_AGE);
        let mut entries = self.entries();

        entries.retain(|entry| entry.alive(now));

        if entries.len() >= MAX_SESSIONS {
            entries.remove(0).revoke();
        }

        entries.push(lease.clone());

        (cookie, lease)
    }

    pub fn find(&self, cookie: &str) -> Option<Lease> {
        let wanted = session_id(cookie);
        let now = Instant::now();

        self.entries()
            .iter()
            .find(|entry| same(entry.session, wanted))
            .filter(|entry| entry.alive(now))
            .cloned()
    }

    pub fn through_ingress(&self, session: SessionId) -> Lease {
        self.lease(session, Instant::now() + INGRESS_LEASE)
    }

    pub fn revoke(&self, cookie: &str) {
        let wanted = session_id(cookie);

        self.entries().retain(|entry| {
            let kept = !same(entry.session, wanted);

            if !kept {
                entry.revoke();
            }

            kept
        });
    }

    // ! Closes every open event channel, which would otherwise hold the server's end back.
    pub fn end_all(&self) {
        self.closing.cancel();
    }

    fn lease(&self, session: SessionId, expires_at: Instant) -> Lease {
        Lease {
            session,
            expires_at,
            revoked: self.closing.child_token(),
        }
    }

    fn entries(&self) -> MutexGuard<'_, Vec<Lease>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
