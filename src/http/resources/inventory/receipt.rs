use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;

use super::Named;
use crate::http::resources::described;
use crate::models::inventory::{Receipt, StockMovement};
use crate::support::decimal::round_half_up;
use crate::support::money;

/// Goods received. Needs the location, supplier and user loaded; the lines only for a single receipt.
#[derive(Serialize, ToSchema)]
pub struct ReceiptResource {
    pub id: u64,
    #[schema(inline)]
    pub location: Named,
    #[schema(value_type = Option<Named>, inline, required = true)]
    pub supplier: Option<Named>,
    #[schema(required = true)]
    pub document_number: Option<String>,
    #[schema(required = true)]
    pub notes: Option<String>,
    #[schema(required = true)]
    pub user: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = i64, required = false)]
    pub line_count: Option<u64>,
    /// The sum of the lines' totals, each rounded to 2 decimals; lines without a purchase price count as 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = String, required = false)]
    pub total: Option<String>,
    /// Only on a single receipt.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Vec<ReceiptLine>, inline, required = false)]
    pub lines: Option<Vec<ReceiptLine>>,
}

described!(ReceiptResource);

#[derive(Serialize, ToSchema)]
pub struct ReceiptLine {
    #[schema(inline)]
    pub item: LineItem,
    pub quantity: String,
    #[schema(required = true)]
    pub unit_cost: Option<String>,
    #[schema(required = true)]
    pub total: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct LineItem {
    pub id: u64,
    pub name: String,
    pub part_number: String,
    pub unit: String,
}

impl ReceiptResource {
    /// With the line count and total, as the list and a single receipt have them.
    pub fn new(receipt: Receipt, line_count: u64, total: &Decimal) -> Self {
        let lines = receipt
            .lines
            .try_loaded()
            .map(|lines| lines.iter().map(ReceiptLine::from).collect());

        Self {
            id: receipt.id,
            location: Named {
                id: receipt.location.id,
                name: receipt.location.name.clone(),
            },
            supplier: receipt.supplier.as_ref().map(|supplier| Named {
                id: supplier.id,
                name: supplier.name.clone(),
            }),
            document_number: receipt.document_number,
            notes: receipt.notes,
            user: receipt.user.as_ref().map(|user| user.name.clone()),
            created_at: receipt.created_at,
            line_count: Some(line_count),
            total: Some(money::text(total, 2)),
            lines,
        }
    }
}

/// Needs the item with its unit loaded.
impl From<&StockMovement> for ReceiptLine {
    fn from(line: &StockMovement) -> Self {
        let item = &line.item;

        Self {
            item: LineItem {
                id: item.id,
                name: item.name.clone(),
                part_number: item.part_number.clone(),
                unit: item.unit.name.clone(),
            },
            quantity: money::text(&line.quantity, 3),
            unit_cost: line.unit_cost.as_ref().map(|cost| money::text(cost, 2)),
            total: line
                .unit_cost
                .as_ref()
                .map(|cost| money::text(&round_half_up(&(&line.quantity * cost), 2), 2)),
        }
    }
}
