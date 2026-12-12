use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::enums::inventory::{AdjustmentReason, MovementType};
use crate::models::inventory::StockMovement;

/// A movement to write to the stock ledger.
pub struct Movement {
    pub item_id: u64,
    pub location_id: u64,
    pub r#type: MovementType,
    pub quantity: Decimal,
    pub unit_cost: Option<Decimal>,
    pub receipt_id: Option<u64>,
    pub order_id: Option<u64>,
    pub reason: Option<AdjustmentReason>,
    pub note: Option<String>,
    pub user_id: Option<u64>,
}

impl Movement {
    pub fn new(item_id: u64, location_id: u64, r#type: MovementType, quantity: Decimal) -> Self {
        Self {
            item_id,
            location_id,
            r#type,
            quantity,
            unit_cost: None,
            receipt_id: None,
            order_id: None,
            reason: None,
            note: None,
            user_id: None,
        }
    }
}

/// Writes a movement to the ledger and adds it to the item's stock at the location (PHP log 018). Call it inside the
/// caller's transaction, so both are saved or neither.
pub async fn record_stock_movement(movement: Movement) -> laravel::Result<StockMovement> {
    let Movement {
        item_id,
        location_id,
        quantity,
        ..
    } = &movement;

    // one statement, so two movements at once can't both start from the same balance
    let balance = db::query!(
        "insert into inventory.stock_levels (item_id, location_id, quantity, updated_at)
         values ({item_id}, {location_id}, {quantity}, now())
         on conflict (item_id, location_id)
         do update set quantity = inventory.stock_levels.quantity + excluded.quantity, updated_at = excluded.updated_at
         returning quantity"
    )
    .scalar::<Decimal>()
    .await?
    .unwrap_or_else(|| Decimal::from(0));

    create!(StockMovement {
        item_id: movement.item_id,
        location_id: movement.location_id,
        r#type: movement.r#type,
        quantity: movement.quantity,
        balance_after: balance,
        unit_cost: movement.unit_cost,
        receipt_id: movement.receipt_id,
        order_id: movement.order_id,
        reason: movement.reason,
        note: movement.note,
        user_id: movement.user_id,
    })
    .await
}

/// The item's stock at the location, locked until the transaction ends, e.g. to turn a count into a change.
pub async fn locked_balance(item_id: u64, location_id: u64) -> laravel::Result<Decimal> {
    ensure_stock_level(item_id, location_id).await?;

    Ok(db::query!(
        "select quantity from inventory.stock_levels where item_id = {item_id} and location_id = {location_id} for update"
    )
    .scalar::<Decimal>()
    .await?
    .unwrap_or_else(|| Decimal::from(0)))
}

/// A stock row for the item at the location, at 0 if it had none, e.g. so a part reserved there shows up.
pub async fn ensure_stock_level(item_id: u64, location_id: u64) -> laravel::Result<()> {
    db::query!(
        "insert into inventory.stock_levels (item_id, location_id, quantity, updated_at)
         values ({item_id}, {location_id}, 0, now()) on conflict do nothing"
    )
    .insert()
    .await?;

    Ok(())
}
