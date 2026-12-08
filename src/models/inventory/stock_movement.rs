use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use super::{Item, Receipt};
use crate::enums::inventory::{AdjustmentReason, MovementType};
use crate::models::User;
use crate::models::core::Location;
use crate::models::work::WorkOrder;

/// One line of the stock ledger (PHP log 018): never changed once written.
#[model(table = "inventory.stock_movements")]
pub struct StockMovement {
    pub id: u64,
    pub item_id: u64,
    pub location_id: u64,
    pub r#type: MovementType,
    pub quantity: Decimal,
    pub balance_after: Decimal,
    pub unit_cost: Option<Decimal>,
    pub receipt_id: Option<u64>,
    pub reason: Option<AdjustmentReason>,
    pub note: Option<String>,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,
    pub order_id: Option<u64>,

    #[belongs_to]
    pub item: BelongsTo<Item>,
    #[belongs_to]
    pub location: BelongsTo<Location>,
    #[belongs_to]
    pub receipt: BelongsTo<Option<Receipt>>,
    #[belongs_to]
    pub order: BelongsTo<Option<WorkOrder>>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
