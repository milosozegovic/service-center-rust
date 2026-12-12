use laravel::model::{create, model};
use laravel::time::Timestamp;

use crate::actions::core::last_position;
use crate::support::search_text;

/// A unit of measure (PHP log 010). Each item is counted in one.
#[model(table = "inventory.units")]
pub struct Unit {
    pub id: u64,
    pub name: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Unit {
    /// The unit with this name, compared as search compares text ("kom" is "ком"), or a new one, last in the list
    /// (PHP log 018).
    pub async fn find_or_add(name: &str) -> laravel::Result<Self> {
        let key = search_text::normalize([Some(name)]);
        let units = Unit::query().order_by(Unit::id).get().await?;

        match units
            .into_iter()
            .find(|unit| search_text::normalize([Some(unit.name.as_str())]) == key)
        {
            Some(unit) => Ok(unit),
            None => {
                create!(Unit {
                    name: name.to_owned(),
                    position: last_position("inventory.units").await?,
                })
                .await
            }
        }
    }
}
