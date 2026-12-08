use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use super::WorkOrder;
use crate::enums::work::LineKind;
use crate::models::inventory::Item;

/// A part or labor charged on a work order (PHP log 019).
#[model(table = "work.order_lines")]
pub struct WorkOrderLine {
    pub id: u64,
    pub order_id: u64,
    pub kind: LineKind,
    pub item_id: Option<u64>,
    pub description: Option<String>,
    pub quantity: Decimal,
    /// Both amounts, which one was typed, and the rate they were calculated with (PHP log 006).
    pub unit_price_net: Decimal,
    pub unit_price_gross: Decimal,
    pub price_includes_vat: bool,
    pub vat_rate: Decimal,
    pub ordered_at: Option<Timestamp>,
    pub expected_on: Option<Date>,
    pub arrived_at: Option<Timestamp>,
    /// What's out of stock for this line now, and where (PHP log 019).
    #[default]
    pub consumed_quantity: Decimal,
    pub consumed_location_id: Option<u64>,
    #[default]
    pub position: i32,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<WorkOrder>,
    #[belongs_to]
    pub item: BelongsTo<Option<Item>>,
}
