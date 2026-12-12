use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;

use super::{Movement, record_stock_movement};
use crate::actions::work::mark_arrived_parts;
use crate::enums::inventory::MovementType;
use crate::models::inventory::Receipt;
use crate::support::decimal::round_half_up;

pub struct Delivery {
    pub location_id: u64,
    pub supplier_id: Option<u64>,
    pub document_number: Option<String>,
    pub notes: Option<String>,
}

pub struct Line {
    pub item_id: u64,
    pub quantity: Decimal,
    pub unit_cost: Option<Decimal>,
}

/// Records goods received: the receipt, a movement into stock for each line (PHP log 018), and ordered parts that
/// arrived (PHP log 019).
pub async fn receive_stock(delivery: Delivery, lines: Vec<Line>, user_id: Option<u64>) -> laravel::Result<Receipt> {
    db::transaction(async |_| {
        let receipt = create!(Receipt {
            location_id: delivery.location_id,
            supplier_id: delivery.supplier_id,
            document_number: delivery.document_number,
            notes: delivery.notes,
            user_id: user_id,
        })
        .await?;

        for line in lines {
            record_stock_movement(Movement {
                unit_cost: line.unit_cost.map(|cost| round_half_up(&cost, 2)),
                receipt_id: Some(receipt.id),
                user_id,
                ..Movement::new(
                    line.item_id,
                    receipt.location_id,
                    MovementType::Receipt,
                    line.quantity.clone(),
                )
            })
            .await?;

            mark_arrived_parts(line.item_id, receipt.location_id, line.quantity).await?;
        }

        Ok(receipt)
    })
    .await
}
