use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use super::{Category, StockLevel, StockMovement, Unit};

/// Something the business stocks: a spare part, a consumable, a tool for sale (PHP log 010).
#[model(table = "inventory.items")]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub unit_id: u64,
    pub category_id: Option<u64>,
    pub manufacturer: Option<String>,
    pub part_number: String,
    /// The part number without case, spaces, dots or dashes, for the duplicate warning (PHP log 018).
    #[serde(skip)]
    pub part_number_key: Option<String>,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub compatible_models: Option<String>,
    /// Both amounts, and which one was typed (PHP log 006).
    pub price_net: Option<Decimal>,
    pub price_gross: Option<Decimal>,
    pub price_includes_vat: Option<bool>,
    pub notes: Option<String>,
    #[serde(skip)]
    pub search_text: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub unit: BelongsTo<Unit>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[has_many]
    pub stock_levels: HasMany<StockLevel>,
    #[has_many]
    pub movements: HasMany<StockMovement>,
}
