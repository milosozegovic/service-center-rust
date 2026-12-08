use laravel::Enum;
use serde::{Deserialize, Serialize};

use crate::config::spa::Spa;

/// The UI languages, as the SPA and HTML name them (PHP log 006).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum Language {
    #[serde(rename = "sr-Cyrl")]
    SerbianCyrillic,
    #[serde(rename = "sr-Latn")]
    SerbianLatin,
    #[serde(rename = "en")]
    English,
}

impl Language {
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim() {
            "sr-Cyrl" => Some(Self::SerbianCyrillic),
            "sr-Latn" => Some(Self::SerbianLatin),
            "en" => Some(Self::English),
            _ => None,
        }
    }

    /// APP_LOCALE: what the login page shows, what users have until they choose, and the language of the seed and
    /// of documents.
    pub fn installation() -> Self {
        let config = laravel::config();
        let locale = &config.section::<Spa>().locale;

        Self::from_code(locale).unwrap_or_else(|| panic!("APP_LOCALE is {locale:?}, not sr-Cyrl, sr-Latn or en"))
    }
}
