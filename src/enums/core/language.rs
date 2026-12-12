use laravel::Enum;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::config::spa::Spa;

/// The UI languages, as the SPA and HTML name them (PHP log 006).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum, ToSchema)]
pub enum Language {
    #[serde(rename = "sr-Cyrl")]
    SerbianCyrillic,
    #[serde(rename = "sr-Latn")]
    SerbianLatin,
    #[serde(rename = "en")]
    English,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::SerbianCyrillic, Self::SerbianLatin, Self::English];

    pub fn code(self) -> &'static str {
        match self {
            Self::SerbianCyrillic => "sr-Cyrl",
            Self::SerbianLatin => "sr-Latn",
            Self::English => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.code() == code.trim())
    }

    /// APP_LOCALE: what the login page shows, what users have until they choose, and the language of the seed and
    /// of documents.
    pub fn installation() -> Self {
        let config = laravel::config();
        let locale = &config.section::<Spa>().locale;

        Self::from_code(locale).unwrap_or_else(|| panic!("APP_LOCALE is {locale:?}, not sr-Cyrl, sr-Latn or en"))
    }

    /// The ones users can choose: APP_LANGUAGES, read loosely, as the PHP version did (trimmed, unknown codes left
    /// out), and Serbian in both scripts when it's unset.
    pub fn enabled() -> Vec<Self> {
        let config = laravel::config();
        let codes = &config.section::<Spa>().languages;

        if codes.is_empty() {
            return vec![Self::SerbianCyrillic, Self::SerbianLatin];
        }

        codes.iter().filter_map(|code| Self::from_code(code)).collect()
    }
}
