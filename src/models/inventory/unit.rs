use laravel::model::model;
use laravel::time::Timestamp;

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
