use std::collections::HashMap;

use laravel::db;
use laravel::http::Created;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};

use super::items::number;
use crate::actions::inventory::{Delivery, Line, receive_stock};
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::inventory::ReceiptResource;
use crate::http::resources::{Data, Paginated, WithRelations};
use crate::models::User;
use crate::models::core::Location;
use crate::models::inventory::{Item, Receipt, StockMovement, Supplier};
use crate::policies::inventory::ReceiptPolicy;
use crate::support::validation as v;
use crate::support::{decimal, search_text};

#[laravel::query]
#[derive(Serialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReceiptFilters {
    /// Words to find in the supplier's name or the document number.
    #[param(nullable)]
    search: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    supplier_id: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    location_id: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    page: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    per_page: Option<String>,
}

#[laravel::input]
#[derive(ToSchema)]
pub struct ReceiptRequest {
    /// An active location. Defaults to the first active location.
    location_id: Option<u64>,
    /// An active supplier.
    supplier_id: Option<u64>,
    /// The supplier's invoice or delivery note.
    document_number: Option<String>,
    notes: Option<String>,
    #[schema(value_type = Vec<ReceiptLineRequest>, inline, required = true)]
    lines: Option<Vec<ReceiptLineRequest>>,
}

#[laravel::input]
#[derive(ToSchema)]
pub struct ReceiptLineRequest {
    #[schema(value_type = u64, required = true)]
    item_id: Option<u64>,
    /// In the item's unit.
    #[schema(value_type = f64, required = true)]
    quantity: Option<Value>,
    /// The purchase price per unit: without VAT in the VAT system, as paid outside it.
    #[schema(value_type = Option<f64>)]
    unit_cost: Option<Value>,
}

impl ValidatesRequest for ReceiptRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(ReceiptPolicy::create, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut rules = rules
            .field(
                "location_id",
                [v::exists(
                    Rule::exists(Location::id).filter(Location::archived_at.is_null()),
                )],
            )
            .field(
                "supplier_id",
                [v::exists(
                    Rule::exists(Supplier::id).filter(Supplier::archived_at.is_null()),
                )],
            )
            .field("document_number", [v::max_length(50)])
            .field("notes", [v::max_length(2000)])
            .field("lines", [v::required(), v::min_items(1), v::max_items(200)]);
        rules = v::labels_in(
            rules,
            "inventory.receipt",
            &["location_id", "supplier_id", "document_number", "notes", "lines"],
        );

        // field by field, as Laravel expanded `lines.*.item_id` and the others, so the errors come in its order
        let count = self.lines.as_ref().map_or(0, Vec::len);
        let path = |index: usize, field: &str| format!("lines.{index}.{field}");
        let label = |field: &str| v::attribute_in("inventory.receipt", &format!("lines.*.{field}"));
        for index in 0..count {
            let item = Rule::exists(Item::id).filter(Item::deleted_at.is_null());
            rules = rules
                .field(path(index, "item_id"), (v::required(), v::exists(item)))
                .label(path(index, "item_id"), label("item_id"));
        }
        for index in 0..count {
            rules = rules
                .field(
                    path(index, "quantity"),
                    [
                        v::required(),
                        v::numeric(),
                        v::greater_than(0),
                        v::at_most(1_000_000),
                        v::decimal_places(3),
                    ],
                )
                .label(path(index, "quantity"), label("quantity"));
        }
        for index in 0..count {
            rules = rules
                .field(
                    path(index, "unit_cost"),
                    [
                        v::numeric(),
                        v::at_least(0),
                        v::at_most("99999999.99"),
                        v::decimal_places(2),
                    ],
                )
                .nullable(path(index, "unit_cost"))
                .label(path(index, "unit_cost"), label("unit_cost"));
        }

        Ok(rules)
    }
}

#[utoipa::path(
    get,
    path = "/receipts",
    operation_id = "receipts.index",
    tag = "Receipt",
    summary = "List receipts, newest first, paginated",
    params(ReceiptFilters),
    responses(
        (status = 200, description = "Paginated set of `ReceiptResource`", body = inline(Paginated<ReceiptResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReceiptFilters>,
) -> laravel::Result<Json<Paginated<ReceiptResource>>> {
    user.authorize(ReceiptPolicy::view_any, ()).await?;

    let rules = Rules::new()
        .field("search", [v::max_length(100)])
        .field("supplier_id", [v::integer()])
        .field("location_id", [v::integer()])
        .field("page", [v::integer(), v::at_least(1)])
        .field("per_page", [v::integer(), v::at_least(1), v::at_most(100)]);
    let names = ["search", "supplier_id", "location_id", "page", "per_page"];
    v::check_query(&filters, v::labels(rules, &names)).await?;

    let mut query = Receipt::query().with((Receipt::location, Receipt::supplier, Receipt::user));
    let words = search_text::words(filters.search.as_deref());
    if !words.is_empty() {
        let suppliers = Supplier::query().get().await?;
        for word in words {
            let ids: Vec<u64> = suppliers
                .iter()
                .filter(|supplier| search_text::normalize([Some(supplier.name.as_str())]).contains(&word))
                .map(|supplier| supplier.id)
                .collect();
            let pattern = format!("%{word}%");
            let document = db::raw!(
                "regexp_replace(lower(inventory.receipts.document_number), '[^a-z0-9]', '', 'g') like {pattern}"
            );
            query = query.filter(Receipt::supplier_id.is_in(ids) | document);
        }
    }
    if let Some(id) = number(&filters.supplier_id) {
        query = query.filter(Receipt::supplier_id.eq(id));
    }
    if let Some(id) = number(&filters.location_id) {
        query = query.filter(Receipt::location_id.eq(id));
    }

    let per_page = number(&filters.per_page).unwrap_or(25);
    let page = query.order_by(Receipt::id.desc()).paginate(per_page).await?;
    let ids: Vec<u64> = page.items().iter().map(|receipt| receipt.id).collect();
    let totals = totals(&ids).await?;

    Ok(Json(Paginated::new(page, |receipt| {
        let (count, total) = totals.get(&receipt.id).cloned().unwrap_or_default();
        ReceiptResource::new(receipt, count, &total)
    })?))
}

#[utoipa::path(
    post,
    path = "/receipts",
    operation_id = "receipts.store",
    tag = "Receipt",
    summary = "Receive goods: each line goes into stock at the receipt's location",
    request_body = ReceiptRequest,
    responses(
        (status = 200, description = "`ReceiptResource`", body = inline(Data<WithRelations<ReceiptResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ReceiptRequest>,
) -> laravel::Result<Created<Data<WithRelations<ReceiptResource>>>> {
    let location_id = match input.location_id {
        Some(id) => id,
        None => {
            Location::query()
                .filter(Location::archived_at.is_null())
                .order_by(Location::position)
                .order_by(Location::id)
                .first_or_fail()
                .await?
                .id
        }
    };
    let lines = input
        .lines
        .into_iter()
        .flatten()
        .map(|line| Line {
            item_id: line.item_id.expect("required"),
            quantity: line.quantity.as_ref().and_then(decimal::of).expect("required"),
            unit_cost: line.unit_cost.as_ref().and_then(decimal::of),
        })
        .collect();

    let receipt = receive_stock(
        Delivery {
            location_id,
            supplier_id: input.supplier_id,
            document_number: input.document_number,
            notes: input.notes,
        },
        lines,
        Some(user.id),
    )
    .await?;

    Ok(Created(Data::new(WithRelations(details(receipt.id).await?))))
}

#[utoipa::path(
    get,
    path = "/receipts/{receipt}",
    operation_id = "receipts.show",
    tag = "Receipt",
    summary = "Get a receipt, with its lines and total",
    params(("receipt" = i64, Path, description = "The receipt ID")),
    responses(
        (status = 200, description = "`ReceiptResource`", body = inline(Data<WithRelations<ReceiptResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Bound(receipt): Bound<Receipt>,
) -> laravel::Result<Json<Data<WithRelations<ReceiptResource>>>> {
    user.authorize(ReceiptPolicy::view, &receipt).await?;

    Ok(Json(Data::new(WithRelations(details(receipt.id).await?))))
}

async fn details(id: u64) -> laravel::Result<ReceiptResource> {
    let receipt = Receipt::query()
        .with((
            Receipt::location,
            Receipt::supplier,
            Receipt::user,
            Receipt::lines
                .query(|lines| lines.order_by(StockMovement::id))
                .with(StockMovement::item.with(Item::unit)),
        ))
        .filter(Receipt::id.eq(id))
        .first_or_fail()
        .await?;
    let (count, total) = totals(&[id]).await?.remove(&id).unwrap_or_default();

    Ok(ReceiptResource::new(receipt, count, &total))
}

#[derive(db::FromRow)]
struct Totals {
    receipt_id: i64,
    line_count: i64,
    total: Decimal,
}

/// Each receipt's line count and total: the lines' totals, each rounded to the fening as the resource rounds them.
async fn totals(ids: &[u64]) -> laravel::Result<HashMap<u64, (u64, Decimal)>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let totals = db::query!(
        "select receipt_id, count(*) as line_count, coalesce(sum(round(quantity * unit_cost, 2)), 0) as total \
         from inventory.stock_movements where receipt_id in ({...ids}) group by receipt_id"
    )
    .select_as::<Totals>()
    .await?;

    Ok(totals
        .into_iter()
        .map(|row| (row.receipt_id as u64, (row.line_count as u64, row.total)))
        .collect())
}
