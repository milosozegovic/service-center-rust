use laravel::db::seeder;
use laravel::model::create;

use crate::models::inventory::Unit;

const UNITS: [(&str, &str); 6] = [
    ("ком", "pcs"),
    ("м", "m"),
    ("л", "l"),
    ("мл", "ml"),
    ("кг", "kg"),
    ("г", "g"),
];

/// The common units of measure, in the installation's language (PHP log 018). Only while there are none, so an
/// installation keeps the list it has.
#[seeder]
pub async fn units() -> laravel::Result<()> {
    if Unit::query().exists().await? {
        return Ok(());
    }

    for (position, (sr, en)) in (0..).zip(UNITS) {
        create!(Unit {
            name: super::label(sr, en),
            position
        })
        .await?;
    }

    Ok(())
}
