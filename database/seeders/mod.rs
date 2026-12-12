use laravel::db::seeder;

use crate::enums::core::Language;
use crate::support::serbian_latin;

mod default_user;
mod demo;
mod industry_template;
mod inventory_demo;
mod location;
mod roles;
mod units;

pub use default_user::default_user;
pub use demo::demo;
pub use industry_template::industry_template;
pub use location::location;
pub use roles::roles;
pub use units::units;

/// Runs on every new installation, so it only creates what each one needs.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    roles().await?;
    default_user().await?;
    location().await?;
    units().await?;
    industry_template().await
}

/// A label in the installation's language: the Serbian Cyrillic one, converted for `sr-Latn`, or the English one.
fn label(sr: &str, en: &str) -> String {
    match Language::installation() {
        Language::SerbianCyrillic => sr.to_owned(),
        Language::SerbianLatin => serbian_latin::from_cyrillic(sr),
        Language::English => en.to_owned(),
    }
}
