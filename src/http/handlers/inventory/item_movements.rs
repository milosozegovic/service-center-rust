use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::Rules;
use serde::Serialize;
use utoipa::IntoParams;

use super::items::number;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Paginated;
use crate::http::resources::inventory::StockMovementResource;
use crate::models::inventory::{Item, Receipt, StockMovement};
use crate::models::{Active, User};
use crate::policies::inventory::ItemPolicy;
use crate::support::validation as v;

#[laravel::query]
#[derive(Serialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct MovementFilters {
    #[param(value_type = Option<i64>, nullable)]
    location_id: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    page: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    per_page: Option<String>,
}

#[utoipa::path(
    get,
    path = "/items/{item}/movements",
    operation_id = "items.movements",
    tag = "ItemMovement",
    summary = "The item's stock card: its movements, newest first, paginated",
    params(("item" = i64, Path, description = "The item ID"), MovementFilters),
    responses(
        (status = 200, description = "Paginated set of `StockMovementResource`", body = inline(Paginated<StockMovementResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Bound(Active(item)): Bound<Active<Item>>,
    Query(filters): Query<MovementFilters>,
) -> laravel::Result<Json<Paginated<StockMovementResource>>> {
    user.authorize(ItemPolicy::view, &item).await?;

    let rules = Rules::new()
        .field("location_id", [v::integer()])
        .field("page", [v::integer(), v::at_least(1)])
        .field("per_page", [v::integer(), v::at_least(1), v::at_most(100)]);
    v::check_query(&filters, v::labels(rules, &["location_id", "page", "per_page"])).await?;

    let mut query = StockMovement::query()
        .with((
            StockMovement::location,
            StockMovement::receipt.with(Receipt::supplier),
            StockMovement::order,
            StockMovement::user,
        ))
        .filter(StockMovement::item_id.eq(item.id));
    if let Some(id) = number(&filters.location_id) {
        query = query.filter(StockMovement::location_id.eq(id));
    }
    let per_page = number(&filters.per_page).unwrap_or(20);
    let page = query.order_by(StockMovement::id.desc()).paginate(per_page).await?;

    Ok(Json(Paginated::new(page, StockMovementResource::from)?))
}
