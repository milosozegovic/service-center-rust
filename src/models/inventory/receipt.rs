use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use super::{StockMovement, Supplier};
use crate::models::User;
use crate::models::core::Location;

/// Goods received at a location (PHP log 018). Never edited: a correction puts a mistake right.
#[model(table = "inventory.receipts")]
pub struct Receipt {
    pub id: u64,
    pub location_id: u64,
    pub supplier_id: Option<u64>,
    /// The supplier's invoice or delivery note.
    pub document_number: Option<String>,
    pub notes: Option<String>,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub location: BelongsTo<Location>,
    #[belongs_to]
    pub supplier: BelongsTo<Option<Supplier>>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[has_many]
    pub lines: HasMany<StockMovement>,
}
