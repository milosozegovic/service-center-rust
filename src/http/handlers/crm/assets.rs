use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, Order};
use laravel::http::{Created, NoContent};
use laravel::model::{Relation, create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::openapi::schema::{ObjectBuilder, SchemaType, Type};
use utoipa::{IntoParams, ToSchema};

use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::crm::AssetResource;
use crate::http::resources::{Data, Paginated};
use crate::models::core::CustomField;
use crate::models::crm::{Asset, AssetOwnerChange, AssetType, Client, CustomFields};
use crate::models::{Active, User};
use crate::policies::crm::AssetPolicy;
use crate::support::validation as v;
use crate::support::{collation, search_text};

const SORTS: [&str; 6] = ["created_at", "-created_at", "client", "-client", "type", "-type"];

#[laravel::query]
#[derive(Serialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AssetFilters {
    /// Words to find in the type, brand, model, serial number, searchable custom fields or the owner.
    #[param(nullable)]
    search: Option<String>,
    /// Only this client's assets.
    #[param(value_type = Option<i64>, nullable)]
    client_id: Option<String>,
    /// A column, or the column with a leading "-" for descending. Newest first by default.
    #[param(schema_with = sorts)]
    sort: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    page: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    per_page: Option<String>,
}

#[laravel::input]
#[derive(ToSchema)]
pub struct AssetRequest {
    #[schema(value_type = u64, required = true)]
    client_id: Option<u64>,
    /// An active type, or the one the asset already has.
    #[schema(value_type = u64, required = true)]
    asset_type_id: Option<u64>,
    brand: Option<String>,
    model: Option<String>,
    identifier: Option<String>,
    notes: Option<String>,
    /// Values of the business's own fields, keyed by the field's key (GET /api/asset-fields).
    #[schema(schema_with = submitted_values, required = false)]
    custom_fields: Option<Map<String, Value>>,
}

impl ValidatesRequest for AssetRequest {
    /// Checked before validation, so a user who may not save tools gets 403 rather than validation errors.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        match current(request).await? {
            Some(asset) => request.can(AssetPolicy::update, &asset).await,
            None => request.can(AssetPolicy::create, ()).await,
        }
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let asset = current(request).await?;
        let usable_type = match &asset {
            Some(asset) => AssetType::archived_at.is_null() | AssetType::id.eq(asset.asset_type_id),
            None => AssetType::archived_at.is_null(),
        };

        let mut rules = rules
            .field(
                "client_id",
                (
                    v::required(),
                    v::exists(Rule::exists(Client::id).filter(Client::deleted_at.is_null())),
                ),
            )
            .field(
                "asset_type_id",
                (
                    v::required(),
                    v::exists(Rule::exists(AssetType::id).filter(usable_type)),
                ),
            )
            .field("brand", [v::max_length(100)])
            .field("model", [v::max_length(100)])
            .field("identifier", [v::max_length(100)])
            .field("notes", [v::max_length(5000)]);
        rules = v::labels_in(rules, "crm.asset", &FIELDS);

        let saved = asset.map(|asset| asset.custom_fields.0).unwrap_or_default();
        for field in custom_fields_for(self.asset_type_id).await? {
            let path = format!("custom_fields.{}", field.key);
            rules = rules
                .field(path.clone(), field.rules(saved.get(&field.key)))
                .label(path.clone(), field.label.clone());
            if !field.required {
                rules = rules.nullable(path);
            }
        }

        Ok(rules)
    }
}

const FIELDS: [&str; 6] = ["client_id", "asset_type_id", "brand", "model", "identifier", "notes"];

impl AssetRequest {
    /// The tool's values after this request, as the PHP version's `customFieldValues` had them: values of fields that
    /// aren't active for the type (archived, or another type's) are kept, and a cleared one is removed. Keys without
    /// a field are dropped.
    async fn values(&self, mut values: Map<String, Value>) -> laravel::Result<CustomFields> {
        let submitted = self.custom_fields.clone().unwrap_or_default();

        for field in custom_fields_for(self.asset_type_id).await? {
            match field.cast(submitted.get(&field.key).unwrap_or(&Value::Null)) {
                Some(value) => values.insert(field.key, value),
                None => values.remove(&field.key),
            };
        }

        Ok(CustomFields(values))
    }
}

#[utoipa::path(
    get,
    path = "/assets",
    operation_id = "assets.index",
    tag = "Asset",
    summary = "List assets, paginated",
    params(AssetFilters),
    responses(
        (status = 200, description = "Paginated set of `AssetResource`", body = inline(Paginated<AssetResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AssetFilters>,
) -> laravel::Result<Json<Paginated<AssetResource>>> {
    user.authorize(AssetPolicy::view_any, ()).await?;

    let rules = Rules::new()
        .field("search", [v::max_length(100)])
        .field("client_id", [v::integer()])
        .field("sort", [v::one_of(SORTS)])
        .field("page", [v::integer(), v::at_least(1)])
        .field("per_page", [v::integer(), v::at_least(1), v::at_most(100)]);
    v::check_query(
        &filters,
        v::labels(rules, &["search", "client_id", "sort", "page", "per_page"]),
    )
    .await?;

    let mut query = Asset::query()
        .filter(Asset::deleted_at.is_null())
        .with((Asset::client, Asset::asset_type));
    // a word may be in the tool or in its owner, archived owners included
    for word in search_text::words(filters.search.as_deref()) {
        let pattern = format!("%{word}%");
        query = query.filter(
            Asset::search_text.contains(&word)
                | db::raw!(
                    "exists (select 1 from crm.clients where crm.clients.id = crm.assets.client_id \
                     and crm.clients.search_text like {pattern})"
                ),
        );
    }
    if let Some(client_id) = filters
        .client_id
        .as_deref()
        .and_then(|id| id.trim().parse::<u64>().ok())
    {
        query = query.filter(Asset::client_id.eq(client_id));
    }

    let sort = filters.sort.as_deref().unwrap_or("-created_at");
    let (order, id) = order(sort);
    let page = query.order_by(order).order_by(id).paginate(filters.per_page()).await?;

    Ok(Json(Paginated::new(page, AssetResource::from)?))
}

#[utoipa::path(
    post,
    path = "/assets",
    operation_id = "assets.store",
    tag = "Asset",
    summary = "Create an asset",
    request_body = AssetRequest,
    responses(
        // Scramble's description said 200, and the SPA's types read it (ideas/014)
        (status = 200, description = "`AssetResource`", body = inline(Data<AssetResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(Valid(input): Valid<AssetRequest>) -> laravel::Result<Created<Data<AssetResource>>> {
    let custom_fields = input.values(Map::new()).await?;
    let mut asset = create!(Asset {
        client_id: input.client_id.expect("required"),
        asset_type_id: input.asset_type_id.expect("required"),
        brand: input.brand,
        model: input.model,
        identifier: input.identifier,
        notes: input.notes,
        custom_fields: custom_fields,
    })
    .await?;
    asset.load((Asset::client, Asset::asset_type)).await?;

    Ok(Created(Data::new(asset.into())))
}

#[utoipa::path(
    get,
    path = "/assets/{asset}",
    operation_id = "assets.show",
    tag = "Asset",
    summary = "Get an asset, with its owner history",
    params(("asset" = i64, Path, description = "The asset ID")),
    responses(
        (status = 200, description = "`AssetResource`", body = inline(Data<AssetResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Bound(Active(asset)): Bound<Active<Asset>>,
) -> laravel::Result<Json<Data<AssetResource>>> {
    user.authorize(AssetPolicy::view, &asset).await?;

    Ok(Json(Data::new(with_history(asset).await?)))
}

#[utoipa::path(
    put,
    path = "/assets/{asset}",
    operation_id = "assets.update",
    tag = "Asset",
    summary = "Update an asset. A new client_id moves it to another owner, and the change is recorded",
    params(("asset" = i64, Path, description = "The asset ID")),
    request_body = AssetRequest,
    responses(
        (status = 200, description = "`AssetResource`", body = inline(Data<AssetResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Bound(Active(mut asset)): Bound<Active<Asset>>,
    Valid(input): Valid<AssetRequest>,
) -> laravel::Result<Json<Data<AssetResource>>> {
    let custom_fields = input.values(asset.custom_fields.0.clone()).await?;
    let previous_owner = asset.client_id;

    db::transaction(async |_| {
        update!(asset {
            client_id: input.client_id.expect("required"),
            asset_type_id: input.asset_type_id.expect("required"),
            brand: input.brand.clone(),
            model: input.model.clone(),
            identifier: input.identifier.clone(),
            notes: input.notes.clone(),
            custom_fields: custom_fields.clone(),
        })
        .await?;

        if asset.client_id != previous_owner {
            create!(AssetOwnerChange {
                asset_id: asset.id,
                from_client_id: previous_owner,
                to_client_id: asset.client_id,
                user_id: Some(user.id),
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(Data::new(with_history(asset).await?)))
}

#[utoipa::path(
    delete,
    path = "/assets/{asset}",
    operation_id = "assets.destroy",
    tag = "Asset",
    summary = "Archive an asset. Work orders that point to it keep it",
    params(("asset" = i64, Path, description = "The asset ID")),
    responses(
        (status = 204, description = "No content"),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Bound(Active(mut asset)): Bound<Active<Asset>>,
) -> laravel::Result<NoContent> {
    user.authorize(AssetPolicy::delete, &asset).await?;

    update!(asset {
        deleted_at: laravel::now()
    })
    .await?;

    Ok(NoContent)
}

/// The tool the route names, when it names one.
async fn current(request: &Request) -> laravel::Result<Option<Asset>> {
    if request.current_route().and_then(|route| route.param("asset")).is_none() {
        return Ok(None);
    }

    let Active(asset) = request.model::<Active<Asset>>("asset").await?;

    Ok(Some(asset))
}

/// The active fields of the chosen type. Without one, only the fields for every type, as PHP's `integer()` gave 0.
async fn custom_fields_for(asset_type_id: Option<u64>) -> laravel::Result<Vec<CustomField>> {
    CustomField::query()
        .scope(|query| CustomField::for_assets(query, Some(asset_type_id.unwrap_or(0))))
        .get()
        .await
}

/// With the owner, the type and the owner history, newest first.
async fn with_history(mut asset: Asset) -> laravel::Result<AssetResource> {
    asset
        .load((
            Asset::client,
            Asset::asset_type,
            Asset::owner_changes
                .query(|changes| {
                    changes
                        .order_by(AssetOwnerChange::created_at.desc())
                        .order_by(AssetOwnerChange::id.desc())
                })
                .with((AssetOwnerChange::from, AssetOwnerChange::to, AssetOwnerChange::user)),
        ))
        .await?;

    Ok(asset.into())
}

impl AssetFilters {
    fn per_page(&self) -> u64 {
        self.per_page
            .as_deref()
            .and_then(|number| number.trim().parse().ok())
            .unwrap_or(25)
    }
}

/// The owner's or the type's name in the request's language, or the date; `id` follows the same direction, as in PHP.
fn order(sort: &str) -> (Order, Order) {
    let descending = sort.starts_with('-');
    let name = |table: &str, column: &str| {
        format!(
            r#"(select name collate "{}" from crm.{table} where crm.{table}.id = crm.assets.{column})"#,
            collation::current()
        )
    };
    let expression = match sort.trim_start_matches('-') {
        "client" => name("clients", "client_id"),
        "type" => name("asset_types", "asset_type_id"),
        _ => "crm.assets.created_at".to_owned(),
    };
    let (order, id) = (db::raw!(AssertSqlSafe(expression)), db::raw!("crm.assets.id"));

    if descending {
        (order.desc(), id.desc())
    } else {
        (order.asc(), id.asc())
    }
}

fn sorts() -> ObjectBuilder {
    ObjectBuilder::new()
        .schema_type(SchemaType::from_iter([Type::String, Type::Null]))
        .enum_values(Some(SORTS.into_iter().map(Some).chain([None])))
}

/// The values of the business's own fields, by key; an empty one clears it.
fn submitted_values() -> ObjectBuilder {
    ObjectBuilder::new().additional_properties(Some(ObjectBuilder::new().schema_type(SchemaType::from_iter([
        Type::String,
        Type::Number,
        Type::Boolean,
        Type::Null,
    ]))))
}
