use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;

use crate::http::resources::described;
use crate::models::inventory::Item;
use crate::support::money;

/// Amounts and quantities are decimal strings, e.g. "12.50" and "2.500" (PHP log 018). Needs the unit and category
/// loaded.
#[derive(Serialize, ToSchema)]
pub struct ItemResource {
    pub id: u64,
    pub name: String,
    pub unit: String,
    #[schema(required = true)]
    pub category_id: Option<u64>,
    #[schema(required = true)]
    pub category: Option<String>,
    #[schema(required = true)]
    pub manufacturer: Option<String>,
    pub part_number: String,
    #[schema(required = true)]
    pub sku: Option<String>,
    #[schema(required = true)]
    pub barcode: Option<String>,
    #[schema(required = true)]
    pub compatible_models: Option<String>,
    #[schema(required = true)]
    pub price_net: Option<String>,
    #[schema(required = true)]
    pub price_gross: Option<String>,
    /// Which amount was typed; null when there's no price.
    #[schema(required = true)]
    pub price_includes_vat: Option<bool>,
    #[schema(required = true)]
    pub notes: Option<String>,
    /// In the list: the stock at all locations, or at the one the list is filtered by.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = String, required = false)]
    pub stock: Option<String>,
    /// In the list: what open work orders reserve, at all locations or the one the list is filtered by.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = String, required = false)]
    pub reserved: Option<String>,
    /// Only on a single item: in stock, reserved and available at each location that has had any.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Vec<StockAtLocation>, inline, required = false)]
    pub stock_levels: Option<Vec<StockAtLocation>>,
    /// Only on a single item: the open work orders that reserve it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Vec<Reservation>, inline, required = false)]
    pub reserved_by: Option<Vec<Reservation>>,
    /// Only on a single item: the latest receipt with a purchase price.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<LastPurchase>, inline, required = false)]
    pub last_purchase: Option<Option<LastPurchase>>,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub created_at: Timestamp,
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    pub updated_at: Timestamp,
}

described!(ItemResource);

#[derive(Serialize, ToSchema)]
pub struct StockAtLocation {
    pub location_id: u64,
    pub location: String,
    pub quantity: String,
    pub reserved: String,
    pub available: String,
}

#[derive(Serialize, ToSchema)]
pub struct Reservation {
    pub order_id: u64,
    pub number: String,
    pub location_id: u64,
    pub quantity: String,
}

#[derive(Serialize, ToSchema)]
pub struct LastPurchase {
    #[schema(required = true)]
    pub unit_cost: Option<String>,
    #[schema(required = true)]
    pub supplier: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: Timestamp,
}

impl ItemResource {
    /// As the list has it: with its stock and what open work orders reserve.
    pub fn listed(item: Item, stock: &Decimal, reserved: &Decimal) -> Self {
        Self {
            stock: Some(money::text(stock, 3)),
            reserved: Some(money::text(reserved, 3)),
            ..Self::from(item)
        }
    }
}

impl From<Item> for ItemResource {
    fn from(item: Item) -> Self {
        let amount = |amount: &Option<Decimal>| amount.as_ref().map(|amount| money::text(amount, 2));

        Self {
            id: item.id,
            unit: item.unit.name.clone(),
            category: item.category.as_ref().map(|category| category.name.clone()),
            price_net: amount(&item.price_net),
            price_gross: amount(&item.price_gross),
            name: item.name,
            category_id: item.category_id,
            manufacturer: item.manufacturer,
            part_number: item.part_number,
            sku: item.sku,
            barcode: item.barcode,
            compatible_models: item.compatible_models,
            price_includes_vat: item.price_includes_vat,
            notes: item.notes,
            stock: None,
            reserved: None,
            stock_levels: None,
            reserved_by: None,
            last_purchase: None,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}
