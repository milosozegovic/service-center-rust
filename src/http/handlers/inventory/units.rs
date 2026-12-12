use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::prelude::*;

use crate::http::openapi::{AuthenticationException, AuthorizationException};
use crate::http::resources::Data;
use crate::http::resources::inventory::{CategoryResource, UnitResource};
use crate::models::User;
use crate::models::inventory::{Category, Unit};
use crate::policies::inventory::ItemPolicy;
use crate::support::collation;

#[utoipa::path(
    get,
    path = "/units",
    operation_id = "units.index",
    tag = "Unit",
    summary = "List the units of measure. Saving an item with a new unit adds it",
    responses(
        (status = 200, description = "Array of `UnitResource`", body = inline(Data<Vec<UnitResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<Vec<UnitResource>>>> {
    user.authorize(ItemPolicy::view_any, ()).await?;

    let units = Unit::query().order_by(Unit::position).order_by(Unit::id).get().await?;

    Ok(Json(Data::new(units.into_iter().map(UnitResource::from).collect())))
}

#[utoipa::path(
    get,
    path = "/item-categories",
    operation_id = "item-categories.index",
    tag = "ItemCategory",
    summary = "List the item categories by name. Saving an item with a new category adds it",
    responses(
        (status = 200, description = "Array of `CategoryResource`", body = inline(Data<Vec<CategoryResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn categories(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<Data<Vec<CategoryResource>>>> {
    user.authorize(ItemPolicy::view_any, ()).await?;

    let categories = Category::query()
        .order_by(by_name())
        .order_by(Category::id)
        .get()
        .await?;

    Ok(Json(Data::new(
        categories.into_iter().map(CategoryResource::from).collect(),
    )))
}

/// By name, in the request's alphabet.
pub fn by_name() -> db::Order {
    db::raw!(AssertSqlSafe(format!(r#"name collate "{}""#, collation::current()))).asc()
}
