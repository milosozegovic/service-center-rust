use crate::enums::core::Language;
use crate::support::lang;

/// The ICU collation for sorting text in the request's language: Č after C and Đ after Dž in Serbian, letter case
/// ignored.
pub fn current() -> &'static str {
    match lang::current() {
        Language::SerbianCyrillic => "sr-Cyrl-x-icu",
        Language::SerbianLatin => "sr-Latn-x-icu",
        Language::English => "und-x-icu",
    }
}
