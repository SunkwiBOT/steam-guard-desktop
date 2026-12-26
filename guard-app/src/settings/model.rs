use steam_kit::folders::Folders;
use steam_kit::locale::Language;
use steam_kit::preferences::{SearchScope, UpdateInterval, VaultLockInterval};

#[derive(Debug, Clone)]
pub struct Settings {
    pub language: Language,
    pub close_to_tray: bool,
    pub show_account_names: bool,
    pub show_steam_ids: bool,
    pub blur_codes: bool,
    pub update_interval: UpdateInterval,
    pub search_scope: SearchScope,
    pub vault_lock_interval: VaultLockInterval,
    pub last_update_check_at: Option<u64>,
    pub vault_offer_dismissed: bool,
    pub folders: Folders,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::Auto,
            close_to_tray: true,
            show_account_names: false,
            show_steam_ids: false,
            blur_codes: false,
            update_interval: UpdateInterval::SixHours,
            search_scope: SearchScope::Both,
            vault_lock_interval: VaultLockInterval::Startup,
            last_update_check_at: None,
            vault_offer_dismissed: false,
            folders: Folders::default(),
        }
    }
}
