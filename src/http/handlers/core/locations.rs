use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{DatabaseRules, Rule, Rules, Sometimes, ValidatesRequest};
use utoipa::ToSchema;

use crate::actions::core::{last_position, reorder};
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::core::LocationResource;
use crate::models::archivable::archived_at;
use crate::models::core::Location;
use crate::policies::core::SettingsPolicy;
use crate::support::lang::t;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct LocationRequest {
    #[schema(value_type = String, required = true)]
    name: Option<String>,
    #[schema(value_type = Option<String>, required = false)]
    address: Sometimes<Option<String>>,
    #[schema(value_type = Option<String>, required = false)]
    phone: Sometimes<Option<String>>,
    /// An archived location isn't offered at intake; its work orders keep it. Ignored when adding one.
    #[schema(value_type = bool, required = false)]
    archived: Option<bool>,
}

impl ValidatesRequest for LocationRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let location = current(request).await?;
        let mut others = Location::query();
        if let Some(location) = &location {
            others = others.filter(Location::id.ne(location.id));
        }
        let names = others.pluck(Location::name).await?;

        let mut rules = rules
            .field(
                "name",
                [
                    v::required(),
                    v::max_length(100),
                    v::unique_name(names.iter().map(String::as_str)),
                ],
            )
            .field("address", [v::max_length(255)])
            .field("phone", [v::max_length(50)]);

        // at least one location stays active
        if let Some(location) = location.filter(|location| location.archived_at.is_none())
            && self.archived == Some(true)
            && !Location::query()
                .filter(Location::archived_at.is_null() & Location::id.ne(location.id))
                .exists()
                .await?
        {
            rules = rules.field("archived", [v::refuse(t("core.errors.last_location"))]);
        }

        Ok(v::labels_in(
            rules,
            "core.location",
            &["name", "address", "phone", "archived"],
        ))
    }
}

#[laravel::input]
#[derive(ToSchema)]
pub struct LocationOrder {
    /// Location ids in the new order.
    #[schema(value_type = Vec<u64>, required = true)]
    ids: Option<Vec<u64>>,
}

impl ValidatesRequest for LocationOrder {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules
            .field("ids", [v::required()])
            .each_value("ids", (v::distinct(), v::exists(Rule::exists(Location::id))));

        Ok(v::labels(rules, &["ids"]))
    }
}

#[utoipa::path(
    get,
    path = "/locations",
    operation_id = "locations.index",
    tag = "Location",
    summary = "List the locations in the business's order, archived ones included",
    responses(
        (status = 200, description = "Array of `LocationResource`", body = inline(Data<Vec<LocationResource>>)),
        (status = 401, response = AuthenticationException),
    ),
)]
pub async fn index() -> laravel::Result<Json<Data<Vec<LocationResource>>>> {
    Ok(Json(Data::new(all().await?)))
}

#[utoipa::path(
    post,
    path = "/locations",
    operation_id = "locations.store",
    tag = "Location",
    summary = "Add a location, last in the list",
    request_body = LocationRequest,
    responses(
        (status = 200, description = "`LocationResource`", body = inline(Data<LocationResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(Valid(input): Valid<LocationRequest>) -> laravel::Result<Created<Data<LocationResource>>> {
    let location = create!(Location {
        name: input.name.expect("required"),
        address: input.address.present().cloned().flatten(),
        phone: input.phone.present().cloned().flatten(),
        position: last_position("core.locations").await?,
    })
    .await?;

    Ok(Created(Data::new(location.into())))
}

#[utoipa::path(
    put,
    path = "/locations/{location}",
    operation_id = "locations.update",
    tag = "Location",
    summary = "Update a location, or archive or restore it. At least one location stays active",
    params(("location" = i64, Path, description = "The location ID")),
    request_body = LocationRequest,
    responses(
        (status = 200, description = "`LocationResource`", body = inline(Data<LocationResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Bound(mut location): Bound<Location>,
    Valid(input): Valid<LocationRequest>,
) -> laravel::Result<Json<Data<LocationResource>>> {
    let archived = match input.archived {
        Some(archived) => archived_at(location.archived_at, archived),
        None => location.archived_at,
    };
    // as PHP's fill: what the request leaves out keeps its value
    let address = input.address.present().cloned().unwrap_or(location.address.clone());
    let phone = input.phone.present().cloned().unwrap_or(location.phone.clone());
    update!(location {
        name: input.name.expect("required"),
        address: address,
        phone: phone,
        archived_at: archived,
    })
    .await?;

    Ok(Json(Data::new(location.into())))
}

#[utoipa::path(
    put,
    path = "/locations/order",
    operation_id = "locations.order",
    tag = "Location",
    summary = "Put the locations in a new order. The first active one is the default at intake",
    request_body = inline(LocationOrder),
    responses(
        (status = 200, description = "Array of `LocationResource`", body = inline(Data<Vec<LocationResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn order(Valid(input): Valid<LocationOrder>) -> laravel::Result<Json<Data<Vec<LocationResource>>>> {
    reorder("core.locations", &input.ids.unwrap_or_default()).await?;

    Ok(Json(Data::new(all().await?)))
}

async fn all() -> laravel::Result<Vec<LocationResource>> {
    let locations = Location::query()
        .order_by(Location::position)
        .order_by(Location::id)
        .get()
        .await?;

    Ok(locations.into_iter().map(LocationResource::from).collect())
}

async fn current(request: &Request) -> laravel::Result<Option<Location>> {
    if request
        .current_route()
        .and_then(|route| route.param("location"))
        .is_none()
    {
        return Ok(None);
    }

    Ok(Some(request.model("location").await?))
}
