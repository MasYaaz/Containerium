rust_i18n::i18n!("locales", fallback = "en");

pub mod domain;
pub mod i18n;
pub mod rt;
pub mod settings;

pub const APP_ID: &str = "com.containerium.Containerium";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
