use laravel::db::{self, col};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::time::civil::Date;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use serde_json::Value;
use utoipa::ToSchema;

use super::work_orders::details;
use crate::actions::work::sync_line_stock;
use crate::enums::work::LineKind;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::work::WorkOrderResource;
use crate::models::User;
use crate::models::inventory::Item;
use crate::models::work::{WorkOrder, WorkOrderLine};
use crate::policies::work::WorkOrderPolicy;
use crate::support::validation as v;
use crate::support::{decimal, money};

#[laravel::input]
#[derive(ToSchema)]
pub struct WorkOrderLineRequest {
    /// Only when adding a line.
    #[schema(value_type = LineKind, required = false)]
    kind: Option<String>,
    /// A part's item; only when adding a line.
    item_id: Option<u64>,
    // not a `Sometimes`, whose rules, `required` included, don't run when it's left out (ideas/019)
    /// What was done; required for labor.
    description: Option<String>,
    /// In the item's unit for a part, e.g. hours or 1 for labor.
    #[schema(value_type = f64, required = true)]
    quantity: Option<Value>,
    /// The unit price as typed; the other amount is derived at the line's VAT rate (PHP log 006).
    #[schema(value_type = f64, required = true)]
    price: Option<Value>,
    #[schema(value_type = bool, required = false)]
    price_includes_vat: Option<bool>,
    /// Parts: ordered from a supplier and not in stock yet (PHP log 019).
    #[schema(value_type = bool, required = false)]
    ordered: Option<bool>,
    /// Parts: when the ordered part should arrive.
    #[schema(value_type = Option<String>, format = DateTime, required = false)]
    expected_on: Option<String>,
}

impl ValidatesRequest for WorkOrderLineRequest {
    /// A line of another work order is a 404, as the PHP version's scoped binding answered, before the permission.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let order: WorkOrder = request.model("work_order").await?;
        current(request, &order).await?;

        request.can(WorkOrderPolicy::update, &order).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let order: WorkOrder = request.model("work_order").await?;
        let line = current(request, &order).await?;
        let kind = line.as_ref().map(|line| line.kind).or_else(|| kind_of(&self.kind));
        let kinds = v::values_of([LineKind::Part, LineKind::Labor]);
        let adding = line.is_none();

        let mut kind_rules = vec![v::enum_value(kinds.iter().map(String::as_str))];
        let mut description = vec![v::max_length(500)];
        if adding {
            kind_rules.insert(0, v::required());
        }
        if kind == Some(LineKind::Labor) {
            description.insert(0, v::required());
        }
        let item = v::exists(Rule::exists(Item::id).filter(Item::deleted_at.is_null()));
        let rules = rules.field("kind", kind_rules);
        let rules = if adding && kind == Some(LineKind::Part) {
            rules.field("item_id", (v::required(), item))
        } else {
            rules.field("item_id", [item])
        };

        let rules = rules
            .field("description", description)
            .field(
                "quantity",
                [
                    v::required(),
                    v::numeric(),
                    v::greater_than(0),
                    v::at_most(1_000_000),
                    v::decimal_places(3),
                ],
            )
            .field(
                "price",
                [
                    v::required(),
                    v::numeric(),
                    v::at_least(0),
                    v::at_most("99999999.99"),
                    v::decimal_places(2),
                ],
            )
            .field("expected_on", [v::valid_date()]);

        Ok(v::labels_in(rules, "work.line", &FIELDS))
    }
}

const FIELDS: [&str; 8] = [
    "kind",
    "item_id",
    "description",
    "quantity",
    "price",
    "price_includes_vat",
    "ordered",
    "expected_on",
];

fn kind_of(kind: &Option<String>) -> Option<LineKind> {
    serde_json::from_value(Value::from(kind.clone()?)).ok()
}

impl WorkOrderLineRequest {
    fn prices(&self, rate: &laravel::numeric::Decimal) -> (laravel::numeric::Decimal, laravel::numeric::Decimal) {
        let price = self.price.as_ref().and_then(decimal::of).expect("required");

        money::amounts(&price, self.price_includes_vat.unwrap_or(false), rate)
    }

    fn expected_on(&self) -> Option<Date> {
        self.expected_on
            .as_deref()
            .and_then(|date| date.get(..10)?.parse().ok())
    }
}

#[utoipa::path(
    post,
    path = "/work-orders/{workOrder}/lines",
    operation_id = "work-orders.lines.store",
    tag = "WorkOrderLine",
    summary = "Add a part or labor. A part is reserved while the work order is open, and leaves stock at once if it's done",
    params(("workOrder" = i64, Path, description = "The work order ID")),
    request_body = WorkOrderLineRequest,
    responses(
        (status = 200, description = "`WorkOrderResource`", body = inline(Data<WorkOrderResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Bound(order): Bound<WorkOrder>,
    Valid(input): Valid<WorkOrderLineRequest>,
) -> laravel::Result<Json<Data<WorkOrderResource>>> {
    db::transaction(async |_| {
        let kind = kind_of(&input.kind).expect("required");
        let part = kind == LineKind::Part;
        let rate = money::vat_rate().await?;
        let (net, gross) = input.prices(&rate);
        let last: Option<i32> = db::table("work.order_lines")
            .filter(col("order_id").eq(order.id))
            .max("position")
            .await?;
        let ordered_at = (part && input.ordered == Some(true)).then(|| laravel::now().timestamp());

        let line = create!(WorkOrderLine {
            order_id: order.id,
            kind,
            item_id: input.item_id.filter(|_| part),
            description: input.description.clone(),
            quantity: input.quantity.as_ref().and_then(decimal::of).expect("required"),
            unit_price_net: net,
            unit_price_gross: gross,
            price_includes_vat: input.price_includes_vat.unwrap_or(false),
            vat_rate: rate,
            ordered_at: ordered_at,
            expected_on: ordered_at.and(input.expected_on()),
            position: last.unwrap_or(0) + 1,
            created_by: user.id,
        })
        .await?;

        sync_line_stock(&order, line, Some(user.id), false).await
    })
    .await?;

    Ok(Json(Data::new(details(order).await?)))
}

#[utoipa::path(
    put,
    path = "/work-orders/{workOrder}/lines/{line}",
    operation_id = "work-orders.lines.update",
    tag = "WorkOrderLine",
    summary = "Change a line's quantity, price, description or \"ordered\" marker. Stock follows a new quantity",
    params(
        ("workOrder" = i64, Path, description = "The work order ID"),
        ("line" = i64, Path, description = "The line ID"),
    ),
    request_body = WorkOrderLineRequest,
    responses(
        (status = 200, description = "`WorkOrderResource`", body = inline(Data<WorkOrderResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Bound(order): Bound<WorkOrder>,
    Bound(mut line): Bound<WorkOrderLine>,
    Valid(input): Valid<WorkOrderLineRequest>,
) -> laravel::Result<Json<Data<WorkOrderResource>>> {
    db::transaction(async |_| {
        let (net, gross) = input.prices(&line.vat_rate);
        // the marker keeps the date it was first set; clearing it clears the dates that go with it
        let ordered = line.kind == LineKind::Part && input.ordered == Some(true);
        let ordered_at = ordered.then(|| line.ordered_at.unwrap_or_else(|| laravel::now().timestamp()));
        let arrived_at = if ordered { line.arrived_at } else { None };

        update!(line {
            description: input.description.clone(),
            quantity: input.quantity.as_ref().and_then(decimal::of).expect("required"),
            unit_price_net: net,
            unit_price_gross: gross,
            price_includes_vat: input.price_includes_vat.unwrap_or(false),
            ordered_at: ordered_at,
            expected_on: ordered_at.and(input.expected_on()),
            arrived_at: arrived_at,
        })
        .await?;

        sync_line_stock(&order, line, Some(user.id), false).await
    })
    .await?;

    Ok(Json(Data::new(details(order).await?)))
}

#[utoipa::path(
    delete,
    path = "/work-orders/{workOrder}/lines/{line}",
    operation_id = "work-orders.lines.destroy",
    tag = "WorkOrderLine",
    summary = "Remove a line. Parts it took from stock go back",
    params(
        ("workOrder" = i64, Path, description = "The work order ID"),
        ("line" = i64, Path, description = "The line ID"),
    ),
    responses(
        (status = 200, description = "`WorkOrderResource`", body = inline(Data<WorkOrderResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Bound(order): Bound<WorkOrder>,
    Bound(line): Bound<WorkOrderLine>,
) -> laravel::Result<Json<Data<WorkOrderResource>>> {
    laravel::abort_unless(line.order_id == order.id, 404)?;
    user.authorize(WorkOrderPolicy::update, &order).await?;

    db::transaction(async |_| {
        let line = sync_line_stock(&order, line, Some(user.id), true).await?;
        line.delete().await
    })
    .await?;

    Ok(Json(Data::new(details(order).await?)))
}

/// The line the route names, when it names one; one of another work order is a 404.
async fn current(request: &Request, order: &WorkOrder) -> laravel::Result<Option<WorkOrderLine>> {
    if request
        .current_route()
        .and_then(|route| route.param("work_order_line"))
        .is_none()
    {
        return Ok(None);
    }

    let line: WorkOrderLine = request.model("work_order_line").await?;
    laravel::abort_unless(line.order_id == order.id, 404)?;

    Ok(Some(line))
}
