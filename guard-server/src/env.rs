use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use guard_app::SERVER_PASSWORD_MIN_CHARS;

use crate::access::{normal_host, Access};
use crate::installation::Installation;
use crate::password::Password;

const DATA_DIR: &str = "DATA_DIR";
const DEFAULT_DATA_DIR: &str = "data";
const HOST: &str = "HOST";
const DEFAULT_HOST: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
const PORT: &str = "PORT";
const DEFAULT_PORT: u16 = 8080;
const PASSWORD: &str = "SGD_PASSWORD";
const PASSWORD_FILE: &str = "SGD_PASSWORD_FILE";
// ! The value `docker-compose.yml` shows: anyone who read it knows it.
const PASSWORD_EXAMPLE: &str = "change-me";
const ALLOWED_HOSTS: &str = "SGD_ALLOWED_HOSTS";
const CONTAINER: &str = "SGD_CONTAINER";
const INGRESS_TRUST: &str = "SGD_INGRESS_TRUST";

pub struct ServerEnv {
    pub data_dir: PathBuf,
    pub address: SocketAddr,
    pub password: Password,
    pub access: Access,
    pub installation: Installation,
}

impl ServerEnv {
    pub fn read() -> anyhow::Result<Self> {
        Self::from_lookup(variable, |path| std::fs::read_to_string(path))
    }

    fn from_lookup(
        lookup: impl Fn(&str) -> Option<String>,
        read: impl Fn(&Path) -> std::io::Result<String>,
    ) -> anyhow::Result<Self> {
        let installation = lookup(CONTAINER)
            .map_or(Ok(Installation::Docker), |value| parse_installation(&value))?;
        // ! Home Assistant passes every on/off option as a variable, off ones included.
        let ingress_trust = lookup(INGRESS_TRUST).is_some_and(|value| {
            let value = value.trim();

            value == "1" || value.eq_ignore_ascii_case("true")
        });
        let ingress = installation == Installation::HomeAssistant;

        if ingress_trust && !ingress {
            bail!(
                "{INGRESS_TRUST} only works in the Home Assistant app ({CONTAINER}={})",
                Installation::HomeAssistant.variable()
            );
        }

        Ok(Self {
            data_dir: lookup(DATA_DIR)
                .unwrap_or_else(|| DEFAULT_DATA_DIR.to_owned())
                .into(),
            address: address(&lookup)?,
            password: password(&lookup, read)?,
            access: Access {
                allowed_hosts: parse_hosts(&lookup(ALLOWED_HOSTS).unwrap_or_default())?,
                ingress,
                ingress_trust,
            },
            installation,
        })
    }
}

// ! Without the password, which a container may only give to the server.
pub fn listening_address() -> anyhow::Result<SocketAddr> {
    address(&variable)
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

fn address(lookup: &impl Fn(&str) -> Option<String>) -> anyhow::Result<SocketAddr> {
    let host = match lookup(HOST) {
        Some(host) => host
            .parse()
            .with_context(|| format!("{HOST} must be an IP address"))?,
        None => DEFAULT_HOST,
    };
    let port = match lookup(PORT) {
        Some(port) => port
            .parse::<u16>()
            .ok()
            .filter(|port| *port > 0)
            .with_context(|| format!("{PORT} must be a whole number from 1 to 65535"))?,
        None => DEFAULT_PORT,
    };

    Ok(SocketAddr::new(host, port))
}

fn password(
    lookup: &impl Fn(&str) -> Option<String>,
    read: impl Fn(&Path) -> std::io::Result<String>,
) -> anyhow::Result<Password> {
    let value = match (lookup(PASSWORD), lookup(PASSWORD_FILE)) {
        (Some(_), Some(_)) => bail!("set {PASSWORD} or {PASSWORD_FILE}, not both"),
        (Some(value), None) => value,
        (None, Some(path)) => read(Path::new(&path))
            .with_context(|| format!("{PASSWORD_FILE}: {path} could not be read"))?
            .trim_end_matches(['\r', '\n'])
            .to_owned(),
        (None, None) => bail!(
            "{PASSWORD} is missing: choose the password that opens the page, {SERVER_PASSWORD_MIN_CHARS} characters or more"
        ),
    };

    if value.trim().starts_with(PASSWORD_EXAMPLE) {
        bail!("{PASSWORD} is still the example value: choose a password of your own");
    }

    if value.chars().count() < SERVER_PASSWORD_MIN_CHARS {
        bail!("{PASSWORD} is too short: use {SERVER_PASSWORD_MIN_CHARS} characters or more");
    }

    Ok(Password::new(&value))
}

fn parse_installation(value: &str) -> anyhow::Result<Installation> {
    Installation::ALL
        .into_iter()
        .find(|known| known.variable() == value.trim())
        .with_context(|| {
            format!(
                "{CONTAINER} must be one of: {}",
                Installation::ALL.map(Installation::variable).join(", ")
            )
        })
}

// ! A `Host` header is compared as a whole: an entry written any other way would never match.
fn parse_hosts(value: &str) -> anyhow::Result<Vec<String>> {
    value
        .split(|c: char| c == ',' || c.is_whitespace())
        .map(normal_host)
        .filter(|host| !host.is_empty())
        .map(|host| {
            let valid = host
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte));

            if !valid {
                bail!("{ALLOWED_HOSTS}: \"{host}\" is not a host name: write it without https://, port or path");
            }

            Ok(host)
        })
        .collect()
}
