use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Rules, ValidatesRequest};
use serde::Serialize;
use utoipa::openapi::schema::{ObjectBuilder, SchemaType, Type};
use utoipa::{IntoParams, ToSchema};

use crate::enums::crm::ClientType;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::crm::ClientResource;
use crate::http::resources::{Data, Paginated};
use crate::models::crm::Client;
use crate::models::{Active, User};
use crate::policies::crm::ClientPolicy;
use crate::support::validation as v;
use crate::support::{collation, search_text};

const SORTS: [&str; 6] = ["name", "-name", "city", "-city", "created_at", "-created_at"];

#[laravel::query]
#[derive(Serialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ClientFilters {
    /// Words to find in the name, phone, email, city or JIB/PDV number, in either script, with or without diacritics.
    #[param(nullable)]
    search: Option<String>,
    /// A column, or the column with a leading "-" for descending.
    #[param(schema_with = sorts)]
    sort: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    page: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    per_page: Option<String>,
}

#[laravel::input]
#[derive(ToSchema)]
pub struct ClientRequest {
    #[schema(value_type = ClientType, required = true)]
    r#type: Option<String>,
    #[schema(value_type = String, required = true)]
    name: Option<String>,
    phone: Option<String>,
    #[schema(format = Email)]
    email: Option<String>,
    address: Option<String>,
    postal_code: Option<String>,
    city: Option<String>,
    /// JIB and PDV number, BiH formats (PHP log 014); only companies have them.
    tax_number: Option<String>,
    vat_number: Option<String>,
    notes: Option<String>,
}

impl ValidatesRequest for ClientRequest {
    /// Checked before validation, so a user who may not save clients gets 403 rather than validation errors.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request
            .current_route()
            .and_then(|route| route.param("client"))
            .is_some()
        {
            let Active(client) = request.model::<Active<Client>>("client").await?;
            return request.can(ClientPolicy::update, &client).await;
        }

        request.can(ClientPolicy::create, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules
            .field("type", [v::required(), v::enum_value(["person", "company"])])
            .field("name", [v::required(), v::max_length(255)])
            .field("phone", [v::max_length(50)])
            .field("email", [v::email(), v::max_length(255)])
            .field("address", [v::max_length(255)])
            .field("postal_code", [v::max_length(20)])
            .field("city", [v::max_length(100)])
            .field("notes", [v::max_length(5000)]);

        // a person's numbers aren't checked, and the model clears them
        let rules = if self.r#type.as_deref() == Some("company") {
            rules
                .field("tax_number", [v::digits(13)])
                .field("vat_number", [v::digits(12)])
        } else {
            rules
        };

        Ok(v::labels_in(rules, "crm.client", &FIELDS))
    }
}

const FIELDS: [&str; 10] = [
    "type",
    "name",
    "phone",
    "email",
    "address",
    "postal_code",
    "city",
    "tax_number",
    "vat_number",
    "notes",
];

#[utoipa::path(
    get,
    path = "/clients",
    operation_id = "clients.index",
    tag = "Client",
    summary = "List clients, paginated",
    params(ClientFilters),
    responses(
        (status = 200, description = "Paginated set of `ClientResource`", body = inline(Paginated<ClientResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ClientFilters>,
) -> laravel::Result<Json<Paginated<ClientResource>>> {
    user.authorize(ClientPolicy::view_any, ()).await?;

    let rules = Rules::new()
        .field("search", [v::max_length(100)])
        .field("sort", [v::one_of(SORTS)])
        .field("page", [v::integer(), v::at_least(1)])
        .field("per_page", [v::integer(), v::at_least(1), v::at_most(100)]);
    v::check_query(&filters, v::labels(rules, &["search", "sort", "page", "per_page"])).await?;

    let mut query = Client::query().filter(Client::deleted_at.is_null());
    for word in search_text::words(filters.search.as_deref()) {
        query = query.filter(Client::search_text.contains(word));
    }

    let page = query
        .order_by(order(filters.sort.as_deref().unwrap_or("name")))
        .order_by(Client::id.asc())
        .paginate(filters.per_page())
        .await?;

    Ok(Json(Paginated::new(page, ClientResource::from)?))
}

#[utoipa::path(
    post,
    path = "/clients",
    operation_id = "clients.store",
    tag = "Client",
    summary = "Create a client",
    request_body = ClientRequest,
    responses(
        // Scramble's description said 200, and the SPA's types read it (ideas/014)
        (status = 200, description = "`ClientResource`", body = inline(Data<ClientResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(Valid(input): Valid<ClientRequest>) -> laravel::Result<Created<Data<ClientResource>>> {
    let client = create!(Client {
        r#type: input.client_type(),
        name: input.name.clone().expect("required"),
        phone: input.phone,
        email: input.email,
        address: input.address,
        postal_code: input.postal_code,
        city: input.city,
        tax_number: input.tax_number,
        vat_number: input.vat_number,
        notes: input.notes,
    })
    .await?;

    Ok(Created(Data::new(client.into())))
}

#[utoipa::path(
    get,
    path = "/clients/{client}",
    operation_id = "clients.show",
    tag = "Client",
    summary = "Get a client",
    params(("client" = i64, Path, description = "The client ID")),
    responses(
        (status = 200, description = "`ClientResource`", body = inline(Data<ClientResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Bound(Active(client)): Bound<Active<Client>>,
) -> laravel::Result<Json<Data<ClientResource>>> {
    user.authorize(ClientPolicy::view, &client).await?;

    Ok(Json(Data::new(client.into())))
}

#[utoipa::path(
    put,
    path = "/clients/{client}",
    operation_id = "clients.update",
    tag = "Client",
    summary = "Update a client",
    params(("client" = i64, Path, description = "The client ID")),
    request_body = ClientRequest,
    responses(
        (status = 200, description = "`ClientResource`", body = inline(Data<ClientResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Bound(Active(mut client)): Bound<Active<Client>>,
    Valid(input): Valid<ClientRequest>,
) -> laravel::Result<Json<Data<ClientResource>>> {
    update!(client {
        r#type: input.client_type(),
        name: input.name.clone().expect("required"),
        phone: input.phone,
        email: input.email,
        address: input.address,
        postal_code: input.postal_code,
        city: input.city,
        tax_number: input.tax_number,
        vat_number: input.vat_number,
        notes: input.notes,
    })
    .await?;

    Ok(Json(Data::new(client.into())))
}

#[utoipa::path(
    delete,
    path = "/clients/{client}",
    operation_id = "clients.destroy",
    tag = "Client",
    summary = "Archive a client. History that points to the client keeps it",
    params(("client" = i64, Path, description = "The client ID")),
    responses(
        (status = 204, description = "No content"),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Bound(Active(mut client)): Bound<Active<Client>>,
) -> laravel::Result<NoContent> {
    user.authorize(ClientPolicy::delete, &client).await?;

    update!(client {
        deleted_at: laravel::now()
    })
    .await?;

    Ok(NoContent)
}

impl ClientRequest {
    fn client_type(&self) -> ClientType {
        match self.r#type.as_deref() {
            Some("company") => ClientType::Company,
            _ => ClientType::Person,
        }
    }
}

impl ClientFilters {
    fn per_page(&self) -> u64 {
        self.per_page
            .as_deref()
            .and_then(|number| number.trim().parse().ok())
            .unwrap_or(25)
    }
}

fn sorts() -> ObjectBuilder {
    ObjectBuilder::new()
        .schema_type(SchemaType::from_iter([Type::String, Type::Null]))
        .enum_values(Some(SORTS.into_iter().map(Some).chain([None])))
}

/// A column, descending with a leading "-". Text columns sort in the request's language; rows then sort by id.
fn order(sort: &str) -> db::Order {
    let column = match sort.trim_start_matches('-') {
        "city" => "city",
        "created_at" => "created_at",
        _ => "name",
    };
    let expression = match column {
        "created_at" => column.to_owned(),
        text => format!(r#"{text} collate "{}""#, collation::current()),
    };
    let order = db::raw!(AssertSqlSafe(expression));

    if sort.starts_with('-') {
        order.desc()
    } else {
        order.asc()
    }
}
