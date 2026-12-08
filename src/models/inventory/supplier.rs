use laravel::model::model;
use laravel::time::Timestamp;

/// Where stock comes from (PHP log 010). Receipts name the supplier.
#[model(table = "inventory.suppliers")]
pub struct Supplier {
    pub id: u64,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub notes: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
