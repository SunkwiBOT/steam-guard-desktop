use std::time::{Duration, Instant};

const FREE_FAILURES: u32 = 5;
const FIRST_WAIT: Duration = Duration::from_secs(30);
// ! Useless against a session that fails on purpose as soon
// as each wait ends: only closing that session stops it.
const LONGEST_WAIT: Duration = Duration::from_secs(5 * 60);

// ! Whoever typed them: behind a proxy every visitor has the same address.
#[derive(Default)]
pub(crate) struct PasswordAttempts {
    failures: u32,
    refused_until: Option<Instant>,
}

impl PasswordAttempts {
    pub(crate) fn wait(&self) -> Option<Duration> {
        self.wait_at(Instant::now())
    }

    fn wait_at(&self, now: Instant) -> Option<Duration> {
        self.refused_until?
            .checked_duration_since(now)
            .filter(|wait| !wait.is_zero())
    }

    pub(crate) fn fail(&mut self) -> Option<Duration> {
        self.fail_at(Instant::now())
    }

    fn fail_at(&mut self, now: Instant) -> Option<Duration> {
        self.failures = self.failures.saturating_add(1);

        let waits_before = self.failures.checked_sub(FREE_FAILURES)?;
        let wait = FIRST_WAIT
            .saturating_mul(2_u32.saturating_pow(waits_before))
            .min(LONGEST_WAIT);
        self.refused_until = Some(now + wait);

        Some(wait)
    }

    pub(crate) fn succeed(&mut self) {
        *self = Self::default();
    }
}
