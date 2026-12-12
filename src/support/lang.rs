//! The server's texts in the request's language (ideas/007): the PHP version's `lang/` folder as JSON, compiled in.
//! Serbian is written in Cyrillic and Latin is derived when the files load, except for the validation messages, which
//! keep laravel-lang's own Latin wording, as the PHP version had it (ideas/013).

use std::collections::HashMap;
use std::sync::LazyLock;

use serde_json::{Map, Value};

use crate::enums::core::Language;
use crate::support::serbian_latin;

/// The request's language, as `set_language` chose it; elsewhere, the installation's.
pub fn current() -> Language {
    laravel::context::get_hidden(CONTEXT_KEY).unwrap_or_else(Language::installation)
}

pub fn set_current(language: Language) {
    laravel::context::add_hidden(CONTEXT_KEY, language);
}

/// A text in the request's language, by file and path (`core.user.name`), or by its English sentence for the few
/// sentences Laravel kept in `lang/sr_Cyrl.json`.
pub fn t(key: &str) -> String {
    t_in(current(), key)
}

/// A key missing in a language falls back to Cyrillic, as in the SPA. A sentence is its own English text.
pub fn t_in(language: Language, key: &str) -> String {
    find(language, key)
        .or_else(|| find_in_files(Language::SerbianCyrillic, key))
        .unwrap_or(key)
        .to_owned()
}

/// A text in the request's language, without falling back, such as a form's own name for a field.
pub fn get(key: &str) -> Option<String> {
    find(current(), key).map(str::to_owned)
}

/// Laravel's placeholders: `:count` for the value, `:Count` and `:COUNT` for it capitalized or in capitals.
pub fn replace(text: &str, replacements: &[(&str, &str)]) -> String {
    let mut replacements = replacements.to_vec();
    replacements.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));

    let mut text = text.to_owned();
    for (name, value) in replacements {
        text = text
            .replace(&format!(":{}", capitalize(name)), &capitalize(value))
            .replace(&format!(":{}", name.to_uppercase()), &value.to_uppercase())
            .replace(&format!(":{name}"), value);
    }

    text
}

const CONTEXT_KEY: &str = "language";

struct Catalog {
    /// The files, by name.
    files: Map<String, Value>,
    /// Whole sentences, keyed by their English text.
    sentences: HashMap<String, String>,
}

macro_rules! files {
    ($language:literal: $($file:literal),+) => {
        Map::from_iter([$((
            $file.to_owned(),
            parse::<Value>(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/lang/", $language, "/", $file, ".json"))),
        )),+])
    };
}

static CATALOGS: LazyLock<HashMap<Language, Catalog>> = LazyLock::new(|| {
    let cyrillic = Catalog {
        files: files![
            "sr-Cyrl": "auth", "core", "crm", "documents", "errors", "inventory", "pagination", "validation", "work"
        ],
        sentences: parse(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/lang/sr-Cyrl.json"))),
    };

    let mut latin = Catalog {
        files: to_latin(Value::Object(cyrillic.files.clone()))
            .as_object()
            .cloned()
            .unwrap_or_default(),
        sentences: cyrillic
            .sentences
            .iter()
            .map(|(key, text)| (key.clone(), serbian_latin::from_cyrillic(text)))
            .collect(),
    };
    latin.files.extend(files!["sr-Latn": "validation"]);

    let english = Catalog {
        files: files![
            "en": "auth", "core", "crm", "documents", "errors", "inventory", "pagination", "validation", "work"
        ],
        sentences: HashMap::new(),
    };

    HashMap::from([
        (Language::SerbianCyrillic, cyrillic),
        (Language::SerbianLatin, latin),
        (Language::English, english),
    ])
});

fn find(language: Language, key: &str) -> Option<&'static str> {
    CATALOGS[&language]
        .sentences
        .get(key)
        .map(String::as_str)
        .or_else(|| find_in_files(language, key))
}

fn find_in_files(language: Language, key: &str) -> Option<&'static str> {
    let (file, path) = key.split_once('.')?;

    find_in(CATALOGS[&language].files.get(file)?, path)
}

/// A key may hold a dot itself, such as `options.*`, so the rest of the path is tried whole first.
fn find_in<'a>(value: &'a Value, path: &str) -> Option<&'a str> {
    if let Some(text) = value.get(path).and_then(Value::as_str) {
        return Some(text);
    }

    let (segment, rest) = path.split_once('.')?;
    find_in(value.get(segment)?, rest)
}

fn to_latin(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(serbian_latin::from_cyrillic(&text)),
        Value::Array(values) => Value::Array(values.into_iter().map(to_latin).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(key, value)| (key, to_latin(value))).collect()),
        other => other,
    }
}

fn parse<T: serde::de::DeserializeOwned>(json: &str) -> T {
    serde_json::from_str(json).expect("the lang/ files are valid JSON")
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_come_in_each_language() {
        assert_eq!(t_in(Language::SerbianCyrillic, "core.user.language"), "језик");
        assert_eq!(t_in(Language::SerbianLatin, "core.user.language"), "jezik");
        assert_eq!(t_in(Language::English, "core.user.language"), "language");
    }

    #[test]
    fn latin_validation_messages_are_laravel_langs_own() {
        assert_eq!(
            t_in(Language::SerbianCyrillic, "validation.required"),
            "Поље :attribute је обавезно."
        );
        assert_eq!(
            t_in(Language::SerbianLatin, "validation.required"),
            "Polje :attribute je obavezno."
        );
        assert_eq!(
            t_in(Language::SerbianCyrillic, "validation.any_of"),
            "Поље :attribute је неважеће."
        );
        assert_eq!(
            t_in(Language::SerbianLatin, "validation.any_of"),
            "Polje :attribute je neispravno."
        );
        assert_eq!(
            t_in(Language::English, "validation.min.string"),
            "The :attribute field must be at least :min characters."
        );
    }

    #[test]
    fn sentences_are_keyed_by_their_english_text() {
        let key = "The provided password does not match your current password.";

        assert_eq!(
            t_in(Language::SerbianCyrillic, key),
            "Унели сте лозинку која се не поклапа са Вашом лозинком."
        );
        assert_eq!(
            t_in(Language::SerbianLatin, key),
            "Uneli ste lozinku koja se ne poklapa sa Vašom lozinkom."
        );
        assert_eq!(t_in(Language::English, key), key);
    }

    #[test]
    fn a_missing_key_falls_back_to_cyrillic_then_to_itself() {
        assert_eq!(
            t_in(Language::English, "validation.attributes.current_password"),
            "Тренутна лозинка"
        );
        assert_eq!(t_in(Language::English, "core.nothing.here"), "core.nothing.here");
    }

    #[test]
    fn a_key_may_hold_a_dot() {
        assert_eq!(t_in(Language::SerbianCyrillic, "crm.custom_field.options.*"), "опција");
    }

    #[test]
    fn placeholders_are_filled_in_as_laravel_does() {
        assert_eq!(
            replace(":Name, :name, :NAME (:names)", &[("name", "марко"), ("names", "2")]),
            "Марко, марко, МАРКО (2)"
        );
    }
}
