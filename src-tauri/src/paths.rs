use std::path::PathBuf;

use guard_app::DATABASE_FILE;
use steam_kit::desktop::data_folder;

pub fn config_dir() -> PathBuf {
    data_folder::path(env!("DATA_FOLDER"))
}

pub fn database_path() -> PathBuf {
    config_dir().join(DATABASE_FILE)
}
