use laravel::time::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;

use super::Named;
use crate::enums::inventory::{AdjustmentReason, MovementType};
use crate::http::resources::described;
use crate::models::inventory::StockMovement;
use crate::support::money;

/// A line of an item's stock card. Needs the location, the receipt with its supplier, the work order and the user
/// loaded.
#[derive(Serialize, ToSchema)]
pub struct StockMovementResource {
    pub id: u64,
    pub r#type: MovementType,
    /// Positive in, negative out.
    pub quantity: String,
    /// The stock at the location after this movement.
    pub balance_after: String,
    #[schema(required = true)]
    pub unit_cost: Option<String>,
    #[schema(inline)]
    pub location: Named,
    #[schema(value_type = Option<MovementReceipt>, inline, required = true)]
    pub receipt: Option<MovementReceipt>,
    #[schema(value_type = Option<MovementOrder>, inline, required = true)]
    pub order: Option<MovementOrder>,
    #[schema(required = true)]
    pub reason: Option<AdjustmentReason>,
    #[schema(required = true)]
    pub note: Option<String>,
    #[schema(required = true)]
    pub user: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: Timestamp,
}

described!(StockMovementResource);

#[derive(Serialize, ToSchema)]
pub struct MovementReceipt {
    pub id: u64,
    #[schema(required = true)]
    pub document_number: Option<String>,
    #[schema(required = true)]
    pub supplier: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct MovementOrder {
    pub id: u64,
    pub number: String,
}

impl From<StockMovement> for StockMovementResource {
    fn from(movement: StockMovement) -> Self {
        let receipt = movement.receipt.as_ref().map(|receipt| MovementReceipt {
            id: receipt.id,
            document_number: receipt.document_number.clone(),
            supplier: receipt.supplier.as_ref().map(|supplier| supplier.name.clone()),
        });
        let order = movement.order.as_ref().map(|order| MovementOrder {
            id: order.id,
            number: order.number.clone(),
        });

        Self {
            id: movement.id,
            r#type: movement.r#type,
            quantity: money::text(&movement.quantity, 3),
            balance_after: money::text(&movement.balance_after, 3),
            unit_cost: movement.unit_cost.as_ref().map(|cost| money::text(cost, 2)),
            location: Named {
                id: movement.location.id,
                name: movement.location.name.clone(),
            },
            receipt,
            order,
            reason: movement.reason,
            note: movement.note,
            user: movement.user.as_ref().map(|user| user.name.clone()),
            created_at: movement.created_at,
        }
    }
}
