use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

const MAX_FAILURES: u32 = 5;
pub const LOCKOUT: Duration = Duration::from_secs(30);
const QUIET: Duration = Duration::from_secs(15 * 60);
const MAX_CLIENTS: usize = 1_000;
// ! An IPv6 subscriber holds a whole /64: counted per address, it could take a new one after
// every few tries.
const IPV6_CLIENT_MASK: u128 = u128::MAX << 64;

#[derive(Debug, PartialEq, Eq)]
pub enum SignIn {
    Accepted,
    Refused { news: Option<News> },
    LockedOut { retry_after: Duration },
}

// ! Told once until the client has been quiet for a while, or anyone could fill the log.
#[derive(Debug, PartialEq, Eq)]
pub enum News {
    FirstFailure,
    FirstLockout,
}

struct Client {
    failures: u32,
    locked_until: Option<Instant>,
    lockout_told: bool,
    last_try: Instant,
}

#[derive(Default)]
pub struct SignInAttempts(Mutex<HashMap<IpAddr, Client>>);

#[derive(Default)]
pub struct VaultFailures(Mutex<HashMap<IpAddr, Instant>>);

impl VaultFailures {
    pub fn starts_burst(&self, address: IpAddr) -> bool {
        self.starts_burst_at(address, Instant::now())
    }

    fn starts_burst_at(&self, address: IpAddr, now: Instant) -> bool {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);

        last.retain(|_, last| now.duration_since(*last) < QUIET);
        last.insert(client_of(address), now).is_none()
    }
}

// ! A dual-stack socket shows an IPv4 visitor as `::ffff:a.b.c.d`: it stays that one address,
// not the /64 every IPv4 visitor would share.
pub fn client_of(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(address) => IpAddr::V6(Ipv6Addr::from(u128::from(address) & IPV6_CLIENT_MASK)),
        address => address,
    }
}

impl SignInAttempts {
    pub fn attempt(&self, address: IpAddr, password_matches: bool) -> SignIn {
        self.attempt_at(address, password_matches, Instant::now())
    }

    // ! During a lockout a right password is refused like a wrong one, so a guess tells nothing.
    fn attempt_at(&self, address: IpAddr, password_matches: bool, now: Instant) -> SignIn {
        let address = client_of(address);
        let mut clients = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let locked_until = clients.get(&address).and_then(|known| known.locked_until);

        if let Some(until) = locked_until.filter(|until| now < *until) {
            return SignIn::LockedOut {
                retry_after: until - now,
            };
        }

        if password_matches {
            clients.remove(&address);

            return SignIn::Accepted;
        }

        if clients
            .get(&address)
            .is_some_and(|known| now.duration_since(known.last_try) >= QUIET)
        {
            clients.remove(&address);
        }

        let mut news = None;

        if !clients.contains_key(&address) {
            news = Some(News::FirstFailure);

            if clients.len() >= MAX_CLIENTS {
                forget_oldest(&mut clients, now);
            }
        }

        let known = clients.entry(address).or_insert(Client {
            failures: 0,
            locked_until: None,
            lockout_told: false,
            last_try: now,
        });

        if known.locked_until.take().is_some() {
            known.failures = 0;
        }

        known.failures += 1;
        known.last_try = now;

        if known.failures >= MAX_FAILURES {
            known.locked_until = Some(now + LOCKOUT);

            if !std::mem::replace(&mut known.lockout_told, true) {
                news = Some(News::FirstLockout);
            }
        }

        SignIn::Refused { news }
    }
}

// ! A running lockout goes last, or a flood of new addresses would lift it.
fn forget_oldest(clients: &mut HashMap<IpAddr, Client>, now: Instant) {
    let oldest = clients
        .iter()
        .min_by_key(|(_, known)| {
            let locked = known.locked_until.is_some_and(|until| now < until);

            (locked, known.last_try)
        })
        .map(|(address, _)| *address);

    if let Some(oldest) = oldest {
        clients.remove(&oldest);
    }
}
