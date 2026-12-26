use crate::error_code::ErrorCode;
use crate::APP;
use std::io::Read;
use std::time::Duration;
use steam_kit::error::Result;
use steam_kit::storage::rusqlite::{self, params, OptionalExtension};
use steam_kit::storage::Database;

const TIMEOUT: Duration = Duration::from_secs(15);
const MAX_AVATAR_BYTES: u64 = 512 * 1024;
const MAX_PROFILE_BYTES: u64 = 4 * 1024 * 1024;
const DEFAULT_AVATAR_MIME: &str = "image/jpeg";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub steam_id: u64,
    pub persona_name: String,
    pub avatar: Option<(Vec<u8>, String)>,
    pub fetched_at: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("{}", ErrorCode::ProfileUnavailable)]
    Network,
    #[error("{}", ErrorCode::ProfileUnavailable)]
    Invalid,
}

pub struct FetchedProfile {
    pub profile: Profile,
    pub avatar_failed: bool,
}

struct Parsed {
    persona_name: String,
    avatar_url: Option<String>,
}

// ! Steam answers `<response>`/`<error>` for an unknown
// id; a private profile still exposes its name and avatar.
fn parse(text: &str) -> std::result::Result<Parsed, ProfileError> {
    let document = roxmltree::Document::parse(text).map_err(|_| ProfileError::Invalid)?;
    let root = document.root_element();
    if root.tag_name().name() != "profile" || child_text(root, "error").is_some() {
        return Err(ProfileError::Invalid);
    }
    let persona_name = child_text(root, "steamID")
        .filter(|name| !name.is_empty())
        .ok_or(ProfileError::Invalid)?;
    let avatar_url = child_text(root, "avatarFull").filter(|url| url.starts_with("https://"));
    Ok(Parsed {
        persona_name,
        avatar_url,
    })
}

fn child_text(node: roxmltree::Node<'_, '_>, name: &str) -> Option<String> {
    node.children()
        .find(|child| child.is_element() && child.tag_name().name() == name)
        .map(|child| child.text().unwrap_or_default().trim().to_string())
}

fn client() -> std::result::Result<reqwest::blocking::Client, ProfileError> {
    reqwest::blocking::Client::builder()
        .connect_timeout(TIMEOUT)
        .timeout(TIMEOUT)
        .user_agent(APP.user_agent)
        .build()
        .map_err(|_| ProfileError::Network)
}

fn read_limited(
    response: reqwest::blocking::Response,
    limit: u64,
) -> std::result::Result<(Vec<u8>, Option<String>), ProfileError> {
    if !response.status().is_success() {
        return Err(ProfileError::Network);
    }
    let mime = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty());
    let mut bytes = Vec::new();
    response
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ProfileError::Network)?;
    if bytes.len() as u64 > limit {
        return Err(ProfileError::Invalid);
    }
    Ok((bytes, mime))
}

pub fn fetch(steam_id: u64) -> std::result::Result<FetchedProfile, ProfileError> {
    let client = client()?;
    let response = client
        .get(format!(
            "https://steamcommunity.com/profiles/{steam_id}?xml=1"
        ))
        .send()
        .map_err(|_| ProfileError::Network)?;
    let (bytes, _) = read_limited(response, MAX_PROFILE_BYTES)?;
    let text = String::from_utf8(bytes).map_err(|_| ProfileError::Invalid)?;
    let parsed = parse(&text)?;
    let avatar = parsed
        .avatar_url
        .map(|url| fetch_avatar(&client, &url))
        .transpose();

    Ok(FetchedProfile {
        avatar_failed: avatar.is_err(),
        profile: Profile {
            steam_id,
            persona_name: parsed.persona_name,
            avatar: avatar.unwrap_or_default(),
            fetched_at: steam_kit::util::now_unix() as u64,
        },
    })
}

fn fetch_avatar(
    client: &reqwest::blocking::Client,
    url: &str,
) -> std::result::Result<(Vec<u8>, String), ProfileError> {
    let response = client.get(url).send().map_err(|_| ProfileError::Network)?;
    let (bytes, mime) = read_limited(response, MAX_AVATAR_BYTES)?;
    let mime = mime
        .filter(|value| value.starts_with("image/"))
        .unwrap_or_else(|| DEFAULT_AVATAR_MIME.to_string());

    Ok((bytes, mime))
}

#[derive(Debug, Clone)]
pub struct ProfileStore {
    database: Database,
}

impl ProfileStore {
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    pub fn get(&self, steam_id: u64) -> Result<Option<Profile>> {
        self.database.read("read_profile", |connection| {
            connection
                .query_row(
                    "SELECT steam_id, persona_name, avatar, avatar_mime, fetched_at
                     FROM profile WHERE steam_id = ?1",
                    params![steam_id.to_string()],
                    profile_row,
                )
                .optional()
        })
    }

    pub fn all(&self) -> Result<Vec<Profile>> {
        self.database.read("read_profiles", |connection| {
            connection
                .prepare(
                    "SELECT steam_id, persona_name, avatar, avatar_mime, fetched_at
                     FROM profile ORDER BY steam_id",
                )?
                .query_map([], profile_row)?
                .collect()
        })
    }

    pub fn put(&self, fetched: &FetchedProfile) -> Result<()> {
        let profile = &fetched.profile;

        self.database.transaction("save_profile", |transaction| {
            let (avatar, mime) = match &profile.avatar {
                Some((bytes, mime)) => (Some(bytes.as_slice()), Some(mime.as_str())),
                None => (None, None),
            };
            transaction.execute(
                "INSERT INTO profile (steam_id, persona_name, avatar, avatar_mime, fetched_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(steam_id) DO UPDATE SET
                     persona_name = excluded.persona_name,
                     avatar = CASE WHEN ?6 THEN profile.avatar ELSE excluded.avatar END,
                     avatar_mime = CASE WHEN ?6 THEN profile.avatar_mime ELSE excluded.avatar_mime END,
                     fetched_at = excluded.fetched_at",
                params![
                    profile.steam_id.to_string(),
                    profile.persona_name,
                    avatar,
                    mime,
                    profile.fetched_at as i64,
                    fetched.avatar_failed,
                ],
            )?;
            Ok(())
        })
    }

    pub fn remove(&self, steam_id: u64) -> Result<()> {
        self.database.transaction("remove_profile", |transaction| {
            transaction.execute(
                "DELETE FROM profile WHERE steam_id = ?1",
                params![steam_id.to_string()],
            )?;
            Ok(())
        })
    }
}

fn profile_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Profile> {
    let id: String = row.get(0)?;
    let steam_id = id.parse::<u64>().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let avatar: Option<Vec<u8>> = row.get(2)?;
    let mime: Option<String> = row.get(3)?;
    let fetched_at: i64 = row.get(4)?;
    Ok(Profile {
        steam_id,
        persona_name: row.get(1)?,
        avatar: avatar.map(|bytes| {
            (
                bytes,
                mime.unwrap_or_else(|| DEFAULT_AVATAR_MIME.to_string()),
            )
        }),
        fetched_at: fetched_at.max(0) as u64,
    })
}
