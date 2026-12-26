use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method};
use guard_app::SessionId;
use url::Url;

use crate::sessions::session_id;

// ! The fixed address of the Supervisor on Home Assistant's internal network: every ingress
// request comes from it, and nothing else does.
const INGRESS_PROXY: IpAddr = IpAddr::V4(Ipv4Addr::new(172, 30, 32, 2));
const X_INGRESS_PATH: HeaderName = HeaderName::from_static("x-ingress-path");
const INGRESS_PATH_MAX_LEN: usize = 256;
// ! The Supervisor drops a copy sent by the browser before it adds its own.
const X_REMOTE_USER_ID: HeaderName = HeaderName::from_static("x-remote-user-id");
const X_FORWARDED_PROTO: HeaderName = HeaderName::from_static("x-forwarded-proto");
const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");
const SAME_ORIGIN: &str = "same-origin";
const HTTPS: &str = "https";
// ! Names nobody can register (RFC 6761, RFC 6762, RFC 8375, ICANN's `.internal`): a page
// that rebinds its own name to this server can never be served from one of them.
const LOCAL_ONLY_SUFFIXES: [&str; 4] = [".localhost", ".local", ".home.arpa", ".internal"];
const SESSION_COOKIE: &str = "sgd_session";

pub struct Access {
    // ! Lowercase.
    pub allowed_hosts: Vec<String>,
    // ! Anywhere but in the Home Assistant app, a device may happen to
    // hold the Supervisor's address: it is a visitor like any other.
    pub ingress: bool,
    pub ingress_trust: bool,
}

#[derive(Clone, Copy)]
pub struct Visitor {
    pub address: IpAddr,
    // ! Every browser of one Home Assistant user is the same session.
    pub ingress_session: Option<SessionId>,
}

pub struct HostNotAllowed;

impl Access {
    pub fn admit(&self, headers: &HeaderMap, peer: IpAddr) -> Result<Visitor, HostNotAllowed> {
        let through_ingress = self.through_ingress(peer);

        // ! Home Assistant forwards the browser's own `Host`, which may be any public name.
        if !through_ingress && !host_allowed(headers, &self.allowed_hosts) {
            return Err(HostNotAllowed);
        }

        Ok(Visitor {
            address: peer,
            ingress_session: (self.ingress_trust && through_ingress)
                .then(|| ingress_user(headers))
                .flatten()
                .map(session_id),
        })
    }

    pub fn through_ingress(&self, peer: IpAddr) -> bool {
        self.ingress && peer.to_canonical() == INGRESS_PROXY
    }

    // ! Kept to the app's own ingress path: the other apps Home Assistant shows share its host.
    pub fn session_cookie(
        &self,
        value: &str,
        max_age: Duration,
        headers: &HeaderMap,
        peer: IpAddr,
    ) -> HeaderValue {
        let path = if self.through_ingress(peer) {
            ingress_path(headers).unwrap_or("/")
        } else {
            "/"
        };
        let secure = if over_https(headers) { "; Secure" } else { "" };
        let cookie = format!(
            "{SESSION_COOKIE}={value}; Path={path}; HttpOnly; SameSite=Strict; Max-Age={}{secure}",
            max_age.as_secs()
        );

        HeaderValue::from_str(&cookie).expect("the session value and the path are plain ASCII")
    }
}

pub fn cookie_session(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE).then_some(value))
}

// ! Another port of this host is the same site to the browser, so `SameSite=Strict` still sends
// the cookie: only a page of this very origin may write. An older browser names the source in
// `Origin` only.
pub fn allows_write(method: &Method, headers: &HeaderMap) -> bool {
    if method.is_safe() {
        return true;
    }

    match headers.get(SEC_FETCH_SITE) {
        Some(site) => site.as_bytes().eq_ignore_ascii_case(SAME_ORIGIN.as_bytes()),
        None => from_own_page(headers),
    }
}

// ! A request without `Origin` does not come from a browser page.
pub fn from_own_page(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return true;
    };
    let Some(origin) = origin
        .to_str()
        .ok()
        .and_then(|value| Url::parse(value).ok())
    else {
        return false;
    };
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());

    match (origin.host_str(), host) {
        (Some(name), Some(host)) => match origin.port() {
            Some(port) => host.eq_ignore_ascii_case(&format!("{name}:{port}")),
            None => host.eq_ignore_ascii_case(name),
        },
        _ => false,
    }
}

// ! Two lines are ambiguous: neither is believed.
fn ingress_user(headers: &HeaderMap) -> Option<&str> {
    let mut values = headers.get_all(&X_REMOTE_USER_ID).iter();

    match (values.next(), values.next()) {
        (Some(user), None) => user
            .to_str()
            .ok()
            .filter(|user| !user.trim().is_empty() && !user.contains('\t')),
        _ => None,
    }
}

// ! A malformed path is ignored rather than cleaned: it ends up in a `Set-Cookie` header.
fn ingress_path(headers: &HeaderMap) -> Option<&str> {
    let path = headers.get(&X_INGRESS_PATH)?.to_str().ok()?;
    let valid = path.starts_with('/')
        && path.len() <= INGRESS_PATH_MAX_LEN
        && path.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~')
        });

    valid.then_some(path)
}

// ! Believed from anyone: it only adds `Secure` to the visitor's own cookie.
fn over_https(headers: &HeaderMap) -> bool {
    headers
        .get(&X_FORWARDED_PROTO)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .is_some_and(|scheme| scheme.trim().eq_ignore_ascii_case(HTTPS))
}

// ! A site that rebinds its name to this address (DNS rebinding) is
// same-origin to the browser: only a `Host` that cannot be such a
// name is served. A request without one does not come from a browser.
fn host_allowed(headers: &HeaderMap, allowed_hosts: &[String]) -> bool {
    let Some(host) = headers.get(header::HOST) else {
        return true;
    };
    let Ok(host) = host.to_str() else {
        return false;
    };

    if let Some(bracketed) = host.strip_prefix('[') {
        return bracketed
            .split_once(']')
            .is_some_and(|(address, _)| address.parse::<Ipv6Addr>().is_ok());
    }

    let name = normal_host(host.rsplit_once(':').map_or(host, |(name, _)| name));

    name.parse::<Ipv4Addr>().is_ok()
        || (!name.is_empty() && !name.contains('.'))
        || LOCAL_ONLY_SUFFIXES
            .iter()
            .any(|suffix| name.ends_with(suffix))
        || allowed_hosts.contains(&name)
}

pub fn normal_host(name: &str) -> String {
    name.trim().trim_end_matches('.').to_ascii_lowercase()
}
