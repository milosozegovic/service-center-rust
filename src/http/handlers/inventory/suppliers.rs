use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Rules, Sometimes, ValidatesRequest};
use utoipa::ToSchema;

use super::units::by_name;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::inventory::SupplierResource;
use crate::models::User;
use crate::models::archivable::archived_at;
use crate::models::inventory::Supplier;
use crate::policies::inventory::SupplierPolicy;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct SupplierRequest {
    #[schema(value_type = String, required = true)]
    name: Option<String>,
    #[schema(value_type = Option<String>, required = false)]
    phone: Sometimes<Option<String>>,
    #[schema(value_type = Option<String>, format = Email, required = false)]
    email: Sometimes<Option<String>>,
    #[schema(value_type = Option<String>, required = false)]
    notes: Sometimes<Option<String>>,
    /// An archived supplier isn't offered on new receipts; old receipts keep it. Ignored when adding one.
    #[schema(value_type = bool, required = false)]
    archived: Option<bool>,
}

impl ValidatesRequest for SupplierRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        match current(request).await? {
            Some(supplier) => request.can(SupplierPolicy::update, &supplier).await,
            None => request.can(SupplierPolicy::create, ()).await,
        }
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut others = Supplier::query();
        if let Some(supplier) = current(request).await? {
            others = others.filter(Supplier::id.ne(supplier.id));
        }
        let names = others.pluck(Supplier::name).await?;

        let rules = rules
            .field(
                "name",
                [
                    v::required(),
                    v::max_length(255),
                    v::unique_name(names.iter().map(String::as_str)),
                ],
            )
            .field("phone", [v::max_length(50)])
            .field("email", [v::email(), v::max_length(255)])
            .field("notes", [v::max_length(2000)]);

        Ok(v::labels_in(
            rules,
            "inventory.supplier",
            &["name", "phone", "email", "notes", "archived"],
        ))
    }
}

#[utoipa::path(
    get,
    path = "/suppliers",
    operation_id = "suppliers.index",
    tag = "Supplier",
    summary = "List the suppliers by name, archived ones included",
    responses(
        (status = 200, description = "Array of `SupplierResource`", body = inline(Data<Vec<SupplierResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<Vec<SupplierResource>>>> {
    user.authorize(SupplierPolicy::view_any, ()).await?;

    let suppliers = Supplier::query()
        .order_by(by_name())
        .order_by(Supplier::id)
        .get()
        .await?;

    Ok(Json(Data::new(
        suppliers.into_iter().map(SupplierResource::from).collect(),
    )))
}

#[utoipa::path(
    post,
    path = "/suppliers",
    operation_id = "suppliers.store",
    tag = "Supplier",
    summary = "Add a supplier",
    request_body = SupplierRequest,
    responses(
        (status = 200, description = "`SupplierResource`", body = inline(Data<SupplierResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(Valid(input): Valid<SupplierRequest>) -> laravel::Result<Created<Data<SupplierResource>>> {
    let sent = |field: Sometimes<Option<String>>| field.present().cloned().flatten();
    let supplier = create!(Supplier {
        name: input.name.expect("required"),
        phone: sent(input.phone),
        email: sent(input.email),
        notes: sent(input.notes),
    })
    .await?;

    Ok(Created(Data::new(supplier.into())))
}

#[utoipa::path(
    put,
    path = "/suppliers/{supplier}",
    operation_id = "suppliers.update",
    tag = "Supplier",
    summary = "Update a supplier, or archive or restore it",
    params(("supplier" = i64, Path, description = "The supplier ID")),
    request_body = SupplierRequest,
    responses(
        (status = 200, description = "`SupplierResource`", body = inline(Data<SupplierResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Bound(mut supplier): Bound<Supplier>,
    Valid(input): Valid<SupplierRequest>,
) -> laravel::Result<Json<Data<SupplierResource>>> {
    let archived = match input.archived {
        Some(archived) => archived_at(supplier.archived_at, archived),
        None => supplier.archived_at,
    };
    // as PHP's fill: what the request leaves out keeps its value
    let kept = |field: Sometimes<Option<String>>, current: &Option<String>| {
        field.present().cloned().unwrap_or_else(|| current.clone())
    };
    update!(supplier {
        name: input.name.expect("required"),
        phone: kept(input.phone, &supplier.phone),
        email: kept(input.email, &supplier.email),
        notes: kept(input.notes, &supplier.notes),
        archived_at: archived,
    })
    .await?;

    Ok(Json(Data::new(supplier.into())))
}

async fn current(request: &Request) -> laravel::Result<Option<Supplier>> {
    if request
        .current_route()
        .and_then(|route| route.param("supplier"))
        .is_none()
    {
        return Ok(None);
    }

    Ok(Some(request.model("supplier").await?))
}
