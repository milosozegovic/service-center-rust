use laravel::model::model;
use laravel::time::Timestamp;

/// A branch of the business (PHP log 005). Work orders belong to the one that took them in.
#[model(table = "core.locations")]
pub struct Location {
    pub id: u64,
    pub name: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub archived_at: Option<Timestamp>,
}
