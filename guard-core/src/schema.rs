use steam_kit::storage::Schema;
use steam_kit::{authenticator, folders};

const PROFILE_TABLE: &str = "
-- Public community profile shown on the cards, also while the vault is locked.
CREATE TABLE IF NOT EXISTS profile (
    steam_id     TEXT PRIMARY KEY,
    persona_name TEXT NOT NULL,
    avatar       BLOB,
    avatar_mime  TEXT,
    fetched_at   INTEGER NOT NULL
) STRICT;
";

pub const SCHEMA: Schema = Schema {
    tables: &[authenticator::TABLES, folders::TABLES, PROFILE_TABLE],
    upgrades: &UPGRADES,
    secure_delete_version: 3,
};

// ! Each step must be re-runnable after an interrupted upgrade, and never drops a table.
const UPGRADES: [&str; 4] = [
    "
CREATE TABLE IF NOT EXISTS folder (
    id       TEXT PRIMARY KEY,
    position INTEGER NOT NULL,
    name     TEXT NOT NULL,
    color    TEXT,
    icon     TEXT
) STRICT;

CREATE TABLE IF NOT EXISTS account_folder (
    steam_id  TEXT PRIMARY KEY,
    folder_id TEXT NOT NULL REFERENCES folder(id) ON DELETE CASCADE
) STRICT;

CREATE TABLE IF NOT EXISTS account_color (
    steam_id TEXT PRIMARY KEY,
    color    TEXT NOT NULL
) STRICT;
",
    // ! No table change: this version only owes a `VACUUM`.
    "",
    "
CREATE TABLE IF NOT EXISTS link_wal (
    steam_id  TEXT PRIMARY KEY,
    encrypted INTEGER NOT NULL,
    nonce     TEXT,
    body      TEXT NOT NULL,
    accepted  INTEGER NOT NULL
) STRICT;
",
    "
UPDATE setting SET value = CASE value
    WHEN '\"never\"' THEN '\"NEVER\"'
    WHEN '\"startup\"' THEN '\"STARTUP\"'
    WHEN '\"15m\"' THEN '\"FIFTEEN_MINUTES\"'
    WHEN '\"30m\"' THEN '\"THIRTY_MINUTES\"'
    WHEN '\"1h\"' THEN '\"ONE_HOUR\"'
    WHEN '\"6h\"' THEN '\"SIX_HOURS\"'
    WHEN '\"1d\"' THEN '\"ONE_DAY\"'
    WHEN '\"1w\"' THEN '\"ONE_WEEK\"'
    WHEN '\"display_name\"' THEN '\"DISPLAY_NAME\"'
    WHEN '\"identifier\"' THEN '\"IDENTIFIER\"'
    WHEN '\"both\"' THEN '\"BOTH\"'
    WHEN '\"5m\"' THEN '\"FIVE_MINUTES\"'
    WHEN '\"10m\"' THEN '\"TEN_MINUTES\"'
    WHEN '\"20m\"' THEN '\"TWENTY_MINUTES\"'
    WHEN '\"2h\"' THEN '\"TWO_HOURS\"'
    WHEN '\"4h\"' THEN '\"FOUR_HOURS\"'
    ELSE value
END
WHERE key IN ('update_interval', 'search_scope', 'vault_lock_interval');
",
];
