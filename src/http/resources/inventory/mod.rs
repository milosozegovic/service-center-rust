mod item;
mod receipt;
mod stock_movement;
mod supplier;
mod unit;

pub use item::{ItemResource, LastPurchase, Reservation, StockAtLocation};
pub use receipt::{ReceiptLine, ReceiptResource};
pub use stock_movement::StockMovementResource;
pub use supplier::SupplierResource;
pub use unit::{CategoryResource, UnitResource};

use serde::Serialize;
use utoipa::ToSchema;

/// A location or supplier as a receipt or movement names it.
#[derive(Serialize, ToSchema)]
pub struct Named {
    pub id: u64,
    pub name: String,
}
