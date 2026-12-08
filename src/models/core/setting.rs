use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

/// A business setting, stored as JSON under a key such as "work_orders.numbering".
#[model(table = "core.settings")]
pub struct Setting {
    #[key]
    pub key: String,
    pub value: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
