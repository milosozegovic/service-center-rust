use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "inventory.categories")]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
