use laravel::db;
use laravel::db::Json as JsonColumn;
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::actions::core::{last_position, reorder};
use crate::actions::crm::reindex_assets;
use crate::enums::core::{CustomFieldEntity, CustomFieldType};
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::core::CustomFieldResource;
use crate::models::User;
use crate::models::archivable::archived_at;
use crate::models::core::{AssetField, CustomField};
use crate::models::crm::AssetType;
use crate::policies::core::SettingsPolicy;
use crate::policies::crm::AssetPolicy;
use crate::support::validation as v;

#[laravel::query]
#[derive(Serialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AssetFieldFilters {
    /// Include archived fields, e.g. for the settings screen.
    #[param(value_type = Option<bool>, nullable)]
    archived: Option<String>,
}

#[laravel::input]
#[derive(ToSchema)]
pub struct AssetFieldRequest {
    #[schema(value_type = String, required = true)]
    label: Option<String>,
    /// Set when the field is added; an update keeps the field's type.
    #[schema(value_type = CustomFieldType, required = true)]
    r#type: Option<String>,
    /// The choices of a select field, in order; ignored for other types. A tool keeps a choice removed later.
    #[schema(value_type = Vec<String>, required = true)]
    options: Option<Vec<Option<String>>>,
    /// Null when the field applies to every tool type.
    #[schema(nullable)]
    asset_type_id: Option<u64>,
    #[schema(value_type = bool, required = false)]
    required: Option<bool>,
    /// Part of the tools' search text.
    #[schema(value_type = bool, required = false)]
    searchable: Option<bool>,
    /// An archived field isn't shown; values already entered stay. Ignored when adding one.
    #[schema(value_type = bool, required = false)]
    archived: Option<bool>,
}

impl ValidatesRequest for AssetFieldRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let field = current(request).await?;
        let mut others = CustomField::query().filter(CustomField::of_assets());
        if let Some(field) = &field {
            others = others.filter(CustomField::id.ne(field.id));
        }
        let labels = others.pluck(CustomField::label).await?;

        let mut rules = rules
            .field(
                "label",
                [
                    v::required(),
                    v::max_length(100),
                    v::unique_name(labels.iter().map(String::as_str)),
                ],
            )
            .field("asset_type_id", [v::exists(Rule::exists(AssetType::id))]);

        // an existing field keeps its type, whatever is sent: values already entered might not fit another one
        if field.is_none() {
            rules = rules.field(
                "type",
                [
                    v::required(),
                    v::enum_value(["text", "number", "date", "select", "checkbox"]),
                ],
            );
        }
        if self.field_type(field.as_ref()) == Some(CustomFieldType::Select) {
            rules = rules
                .field("options", [v::required(), v::min_items(1), v::max_items(50)])
                .each_value(
                    "options",
                    [
                        v::required(),
                        v::string(),
                        v::max_length(100),
                        v::distinct_ignoring_case(),
                    ],
                )
                .item_label("options", v::attribute_in("crm.custom_field", "options.*"));
        }

        Ok(v::labels_in(
            rules,
            "crm.custom_field",
            &[
                "label",
                "type",
                "options",
                "asset_type_id",
                "required",
                "searchable",
                "archived",
            ],
        ))
    }
}

impl AssetFieldRequest {
    /// The field's own type on an update; the one sent when adding a field.
    fn field_type(&self, field: Option<&CustomField>) -> Option<CustomFieldType> {
        match field {
            Some(field) => Some(field.r#type),
            None => match self.r#type.as_deref() {
                Some("text") => Some(CustomFieldType::Text),
                Some("number") => Some(CustomFieldType::Number),
                Some("date") => Some(CustomFieldType::Date),
                Some("select") => Some(CustomFieldType::Select),
                Some("checkbox") => Some(CustomFieldType::Checkbox),
                _ => None,
            },
        }
    }

    /// A select's choices, trimmed; none for another type.
    fn options(&self, field_type: Option<CustomFieldType>) -> Option<JsonColumn<Vec<String>>> {
        (field_type == Some(CustomFieldType::Select)).then(|| {
            let options = self.options.iter().flatten().flatten();
            JsonColumn(options.map(|option| option.trim().to_owned()).collect())
        })
    }
}

#[laravel::input]
#[derive(ToSchema)]
pub struct AssetFieldOrder {
    /// Custom field ids in the new order.
    #[schema(value_type = Vec<u64>, required = true)]
    ids: Option<Vec<u64>>,
}

impl ValidatesRequest for AssetFieldOrder {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules.field("ids", [v::required()]).each_value(
            "ids",
            (
                v::distinct(),
                v::exists(Rule::exists(CustomField::id).filter(CustomField::of_assets())),
            ),
        );

        Ok(v::labels(rules, &["ids"]))
    }
}

#[utoipa::path(
    get,
    path = "/asset-fields",
    operation_id = "asset-fields.index",
    tag = "AssetField",
    summary = "List the custom fields of assets, in the order the form shows them",
    params(AssetFieldFilters),
    responses(
        (status = 200, description = "Array of `CustomFieldResource`", body = inline(Data<Vec<CustomFieldResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AssetFieldFilters>,
) -> laravel::Result<Json<Data<Vec<CustomFieldResource>>>> {
    user.authorize(AssetPolicy::view_any, ()).await?;

    v::check_query(
        &filters,
        v::labels(Rules::new().field("archived", [v::boolean()]), &["archived"]),
    )
    .await?;

    let archived_too = matches!(filters.archived.as_deref().map(str::trim), Some("1" | "true"));
    let mut query = CustomField::query().filter(CustomField::of_assets());
    if !archived_too {
        query = query.filter(CustomField::archived_at.is_null());
    }

    Ok(Json(Data::new(ordered(query).await?)))
}

#[utoipa::path(
    post,
    path = "/asset-fields",
    operation_id = "asset-fields.store",
    tag = "AssetField",
    summary = "Add a custom field, last in the form. Its key is made from the label and never changes",
    request_body = AssetFieldRequest,
    responses(
        (status = 200, description = "`CustomFieldResource`", body = inline(Data<CustomFieldResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(Valid(input): Valid<AssetFieldRequest>) -> laravel::Result<Created<Data<CustomFieldResource>>> {
    let field_type = input.field_type(None).expect("validated");
    let label = input.label.clone().expect("required");
    let taken = CustomField::query()
        .filter(CustomField::of_assets())
        .pluck(CustomField::key)
        .await?;

    let field = create!(CustomField {
        entity: CustomFieldEntity::Asset,
        asset_type_id: input.asset_type_id,
        key: CustomField::key_for(&label, &taken),
        label: label,
        r#type: field_type,
        options: input.options(Some(field_type)),
        required: input.required.unwrap_or(false),
        searchable: input.searchable.unwrap_or(false),
        position: last_position("core.custom_fields").await?,
    })
    .await?;

    Ok(Created(Data::new(field.into())))
}

#[utoipa::path(
    put,
    path = "/asset-fields/{assetField}",
    operation_id = "asset-fields.update",
    tag = "AssetField",
    summary = "Update a custom field, or archive or restore it. Its key and type stay",
    params(("assetField" = i64, Path, description = "The asset field ID")),
    request_body = AssetFieldRequest,
    responses(
        (status = 200, description = "`CustomFieldResource`", body = inline(Data<CustomFieldResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Bound(AssetField(mut field)): Bound<AssetField>,
    Valid(input): Valid<AssetFieldRequest>,
) -> laravel::Result<Json<Data<CustomFieldResource>>> {
    let searchable = input.searchable.unwrap_or(false);
    let archived = match input.archived {
        Some(archived) => archived_at(field.archived_at, archived),
        None => field.archived_at,
    };
    // search uses the active searchable fields, so either change alters the tools' search text
    let search_changed = searchable != field.searchable || (searchable && archived != field.archived_at);

    update!(field {
        label: input.label.clone().expect("required"),
        options: input.options(Some(field.r#type)),
        asset_type_id: input.asset_type_id,
        required: input.required.unwrap_or(false),
        searchable: searchable,
        archived_at: archived,
    })
    .await?;
    if search_changed {
        let key = field.key.clone();
        reindex_assets(db::raw!("jsonb_exists(custom_fields, {key})")).await?;
    }

    Ok(Json(Data::new(field.into())))
}

#[utoipa::path(
    put,
    path = "/asset-fields/order",
    operation_id = "asset-fields.order",
    tag = "AssetField",
    summary = "Put the custom fields in a new order, the order the form shows them",
    request_body = inline(AssetFieldOrder),
    responses(
        (status = 200, description = "Array of `CustomFieldResource`", body = inline(Data<Vec<CustomFieldResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn order(Valid(input): Valid<AssetFieldOrder>) -> laravel::Result<Json<Data<Vec<CustomFieldResource>>>> {
    reorder("core.custom_fields", &input.ids.unwrap_or_default()).await?;

    Ok(Json(Data::new(
        ordered(CustomField::query().filter(CustomField::of_assets())).await?,
    )))
}

/// The field the route names, when it names one.
async fn current(request: &Request) -> laravel::Result<Option<CustomField>> {
    if request
        .current_route()
        .and_then(|route| route.param("asset_field"))
        .is_none()
    {
        return Ok(None);
    }

    let AssetField(field) = request.model("asset_field").await?;

    Ok(Some(field))
}

async fn ordered(query: laravel::db::Builder<CustomField>) -> laravel::Result<Vec<CustomFieldResource>> {
    let fields = query
        .order_by(CustomField::position)
        .order_by(CustomField::id)
        .get()
        .await?;

    Ok(fields.into_iter().map(CustomFieldResource::from).collect())
}
