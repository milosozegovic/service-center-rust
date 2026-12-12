use laravel::http::Created;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::Value;
use utoipa::ToSchema;

use super::items::current;
use crate::actions::inventory::{Adjustment, adjust_stock};
use crate::enums::inventory::AdjustmentReason;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::inventory::StockMovementResource;
use crate::models::core::Location;
use crate::models::inventory::{Item, Receipt, StockMovement};
use crate::models::{Active, User};
use crate::policies::inventory::ItemPolicy;
use crate::support::decimal;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct StockAdjustmentRequest {
    /// Any location, archived ones too, so stock left there can be corrected.
    #[schema(value_type = u64, required = true)]
    location_id: Option<u64>,
    #[schema(value_type = AdjustmentReason, required = true)]
    reason: Option<String>,
    /// For "count", the quantity counted; for "damage" and "loss", the quantity that left stock; for "other",
    /// the change, negative for less.
    #[schema(value_type = f64, required = true)]
    quantity: Option<Value>,
    /// Required for "other".
    note: Option<String>,
}

impl ValidatesRequest for StockAdjustmentRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        match current(request).await? {
            Some(item) => request.can(ItemPolicy::adjust, &item).await,
            None => Ok(false),
        }
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let reason = self.reason();
        let other = reason == Some(AdjustmentReason::Other);
        let reasons = v::values_of(AdjustmentReason::ALL);

        let mut quantity = vec![
            v::required(),
            v::numeric(),
            v::decimal_places(3),
            v::at_least(if other { -1_000_000 } else { 0 }),
            v::at_most(1_000_000),
        ];
        match reason {
            Some(AdjustmentReason::Damage | AdjustmentReason::Loss) => quantity.push(v::greater_than(0)),
            Some(AdjustmentReason::Other) => quantity.push(v::not_zero()),
            _ => {}
        }
        let mut note = vec![v::max_length(1000)];
        if other {
            note.insert(0, v::required());
        }

        let rules = rules
            .field("location_id", (v::required(), v::exists(Rule::exists(Location::id))))
            .field(
                "reason",
                [v::required(), v::enum_value(reasons.iter().map(String::as_str))],
            )
            .field("quantity", quantity)
            .field("note", note);

        Ok(v::labels_in(
            rules,
            "inventory.adjustment",
            &["location_id", "reason", "quantity", "note"],
        ))
    }
}

impl StockAdjustmentRequest {
    fn reason(&self) -> Option<AdjustmentReason> {
        serde_json::from_value(Value::from(self.reason.clone()?)).ok()
    }
}

#[utoipa::path(
    post,
    path = "/items/{item}/adjustments",
    operation_id = "items.adjustments",
    tag = "StockAdjustment",
    summary = "Correct an item's stock at a location: a count, damage, loss or another change. A count that matches the stock is refused, as it changes nothing",
    params(("item" = i64, Path, description = "The item ID")),
    request_body = StockAdjustmentRequest,
    responses(
        (status = 200, description = "`StockMovementResource`", body = inline(Data<StockMovementResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Bound(Active(item)): Bound<Active<Item>>,
    Valid(input): Valid<StockAdjustmentRequest>,
) -> laravel::Result<Created<Data<StockMovementResource>>> {
    let movement = adjust_stock(
        Adjustment {
            item_id: item.id,
            location_id: input.location_id.expect("required"),
            reason: input.reason().expect("required"),
            quantity: input.quantity.as_ref().and_then(decimal::of).expect("required"),
            note: input.note,
        },
        Some(user.id),
    )
    .await?;

    let movement = StockMovement::query()
        .with((
            StockMovement::location,
            StockMovement::receipt.with(Receipt::supplier),
            StockMovement::order,
            StockMovement::user,
        ))
        .filter(StockMovement::id.eq(movement.id))
        .first_or_fail()
        .await?;

    Ok(Created(Data::new(movement.into())))
}
