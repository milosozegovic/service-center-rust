use laravel::db::seeder;
use laravel::model::create;

use crate::models::core::Location;

/// Every installation starts with one location, so intake works before locations can be managed (PHP log 016).
#[seeder]
pub async fn location() -> laravel::Result<()> {
    if Location::query().exists().await? {
        return Ok(());
    }

    create!(Location {
        name: super::label("Главна локација", "Main location")
    })
    .await?;

    Ok(())
}
