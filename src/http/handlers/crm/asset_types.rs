use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use utoipa::ToSchema;

use crate::actions::core::{last_position, reorder};
use crate::actions::crm::reindex_assets;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::crm::AssetTypeResource;
use crate::models::User;
use crate::models::archivable::archived_at;
use crate::models::crm::{Asset, AssetType};
use crate::policies::core::SettingsPolicy;
use crate::policies::crm::AssetPolicy;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct AssetTypeRequest {
    #[schema(value_type = String, required = true)]
    name: Option<String>,
    /// An archived type isn't offered for new tools; tools that have it keep it. Ignored when adding one.
    #[schema(value_type = bool, required = false)]
    archived: Option<bool>,
}

impl ValidatesRequest for AssetTypeRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut others = AssetType::query();
        if request
            .current_route()
            .and_then(|route| route.param("asset_type"))
            .is_some()
        {
            let current: AssetType = request.model("asset_type").await?;
            others = others.filter(AssetType::id.ne(current.id));
        }
        let names = others.pluck(AssetType::name).await?;

        let rules = rules.field(
            "name",
            [
                v::required(),
                v::max_length(100),
                v::unique_name(names.iter().map(String::as_str)),
            ],
        );

        Ok(v::labels_in(rules, "crm.asset_type", &["name", "archived"]))
    }
}

#[laravel::input]
#[derive(ToSchema)]
pub struct AssetTypeOrder {
    /// Asset type ids in the new order.
    #[schema(value_type = Vec<u64>, required = true)]
    ids: Option<Vec<u64>>,
}

impl ValidatesRequest for AssetTypeOrder {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules
            .field("ids", [v::required()])
            .each_value("ids", (v::distinct(), v::exists(Rule::exists(AssetType::id))));

        Ok(v::labels(rules, &["ids"]))
    }
}

#[utoipa::path(
    get,
    path = "/asset-types",
    operation_id = "asset-types.index",
    tag = "AssetType",
    summary = "List the asset types in the business's order, archived ones included",
    responses(
        (status = 200, description = "Array of `AssetTypeResource`", body = inline(Data<Vec<AssetTypeResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<Vec<AssetTypeResource>>>> {
    user.authorize(AssetPolicy::view_any, ()).await?;

    Ok(Json(Data::new(all().await?)))
}

#[utoipa::path(
    post,
    path = "/asset-types",
    operation_id = "asset-types.store",
    tag = "AssetType",
    summary = "Add an asset type, last in the list",
    request_body = AssetTypeRequest,
    responses(
        (status = 200, description = "`AssetTypeResource`", body = inline(Data<AssetTypeResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(Valid(input): Valid<AssetTypeRequest>) -> laravel::Result<Created<Data<AssetTypeResource>>> {
    let asset_type = create!(AssetType {
        name: input.name.expect("required"),
        position: last_position("crm.asset_types").await?,
    })
    .await?;

    Ok(Created(Data::new(asset_type.into())))
}

#[utoipa::path(
    put,
    path = "/asset-types/{assetType}",
    operation_id = "asset-types.update",
    tag = "AssetType",
    summary = "Rename an asset type, or archive or restore it. A new name is searchable on its tools right away",
    params(("assetType" = i64, Path, description = "The asset type ID")),
    request_body = AssetTypeRequest,
    responses(
        (status = 200, description = "`AssetTypeResource`", body = inline(Data<AssetTypeResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Bound(mut asset_type): Bound<AssetType>,
    Valid(input): Valid<AssetTypeRequest>,
) -> laravel::Result<Json<Data<AssetTypeResource>>> {
    let name = input.name.expect("required");
    let renamed = name != asset_type.name;
    let archived = match input.archived {
        Some(archived) => archived_at(asset_type.archived_at, archived),
        None => asset_type.archived_at,
    };

    update!(asset_type {
        name: name,
        archived_at: archived
    })
    .await?;
    if renamed {
        reindex_assets(Asset::asset_type_id.eq(asset_type.id)).await?;
    }

    Ok(Json(Data::new(asset_type.into())))
}

#[utoipa::path(
    put,
    path = "/asset-types/order",
    operation_id = "asset-types.order",
    tag = "AssetType",
    summary = "Put the asset types in a new order, the order the type dropdown shows",
    request_body = inline(AssetTypeOrder),
    responses(
        (status = 200, description = "Array of `AssetTypeResource`", body = inline(Data<Vec<AssetTypeResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn order(Valid(input): Valid<AssetTypeOrder>) -> laravel::Result<Json<Data<Vec<AssetTypeResource>>>> {
    reorder("crm.asset_types", &input.ids.unwrap_or_default()).await?;

    Ok(Json(Data::new(all().await?)))
}

async fn all() -> laravel::Result<Vec<AssetTypeResource>> {
    let types = AssetType::query()
        .order_by(AssetType::position)
        .order_by(AssetType::id)
        .get()
        .await?;

    Ok(types.into_iter().map(AssetTypeResource::from).collect())
}
