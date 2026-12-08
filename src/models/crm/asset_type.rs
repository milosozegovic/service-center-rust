use laravel::model::model;
use laravel::time::Timestamp;

/// The business's own kinds of asset, e.g. "Угаона брусилица" (PHP log 008).
#[model(table = "crm.asset_types")]
pub struct AssetType {
    pub id: u64,
    pub name: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub archived_at: Option<Timestamp>,
}
