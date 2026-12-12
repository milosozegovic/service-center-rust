use laravel::db;
use laravel::numeric::Decimal;
use laravel::validation::invalid;

use super::{Movement, locked_balance, record_stock_movement};
use crate::enums::inventory::{AdjustmentReason, MovementType};
use crate::models::inventory::StockMovement;
use crate::support::lang::t;

pub struct Adjustment {
    pub item_id: u64,
    pub location_id: u64,
    pub reason: AdjustmentReason,
    pub quantity: Decimal,
    pub note: Option<String>,
}

/// Corrects an item's stock at a location (PHP log 018). What the quantity means depends on the reason: the quantity
/// counted, the quantity that left stock, or a change up or down.
pub async fn adjust_stock(adjustment: Adjustment, user_id: Option<u64>) -> laravel::Result<StockMovement> {
    db::transaction(async |_| {
        let Adjustment {
            item_id,
            location_id,
            reason,
            quantity,
            note,
        } = adjustment;
        let change = match reason {
            AdjustmentReason::Count => &quantity - &locked_balance(item_id, location_id).await?,
            AdjustmentReason::Damage | AdjustmentReason::Loss => -quantity,
            AdjustmentReason::Other => quantity,
        };

        if change == Decimal::from(0) {
            invalid!(quantity => t("inventory.errors.no_change"));
        }

        record_stock_movement(Movement {
            reason: Some(reason),
            note,
            user_id,
            ..Movement::new(item_id, location_id, MovementType::Adjustment, change)
        })
        .await
    })
    .await
}
