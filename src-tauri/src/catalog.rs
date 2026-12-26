include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

pub fn text(locale: &str, key: &'static str) -> &'static str {
    steam_kit::catalog::text(CATALOG, locale, key)
}
