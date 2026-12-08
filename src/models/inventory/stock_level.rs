use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::core::Location;

/// An item's stock at a location: the sum of its movements there. Read-only; the ledger's writes keep it (PHP log
/// 018). The table's key is the item and the location together, which a model can't have, so the model's key is the
/// item: never find or update one by it.
#[model(table = "inventory.stock_levels")]
pub struct StockLevel {
    #[key]
    pub item_id: u64,
    pub location_id: u64,
    #[default]
    pub quantity: Decimal,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub location: BelongsTo<Location>,
}
