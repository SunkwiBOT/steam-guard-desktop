use steam_kit::identity::AppIdentity;

pub const APP: AppIdentity = AppIdentity {
    name: "Steam Guard Desktop",
    user_agent: concat!("SteamGuardDesktop/", env!("CARGO_PKG_VERSION")),
};

pub mod error_code;
pub mod profile;
pub mod schema;
