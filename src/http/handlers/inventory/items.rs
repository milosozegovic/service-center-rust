use std::collections::HashMap;

use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, Order};
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{Rules, Sometimes, ValidatesRequest, invalid};
use serde::Serialize;
use serde_json::Value;
use utoipa::openapi::schema::{ObjectBuilder, SchemaType, Type};
use utoipa::{IntoParams, ToSchema};

use crate::enums::inventory::MovementType;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::inventory::{ItemResource, LastPurchase, Reservation, StockAtLocation};
use crate::http::resources::{Data, Paginated, WithRelations};
use crate::models::inventory::{Category, Item, Price, Receipt, StockLevel, StockMovement, Unit};
use crate::models::work::WorkOrderLine;
use crate::models::{Active, User};
use crate::policies::inventory::ItemPolicy;
use crate::support::lang::t;
use crate::support::validation as v;
use crate::support::{collation, decimal, money, search_text};

const SORTS: [&str; 10] = [
    "name",
    "-name",
    "manufacturer",
    "-manufacturer",
    "part_number",
    "-part_number",
    "stock",
    "-stock",
    "created_at",
    "-created_at",
];

#[laravel::query]
#[derive(Serialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ItemFilters {
    /// Words to find in the name, manufacturer, category, compatible models, part number, code or barcode.
    #[param(nullable)]
    search: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    category_id: Option<String>,
    /// Stock at this location instead of all of them.
    #[param(value_type = Option<i64>, nullable)]
    location_id: Option<String>,
    /// Only items with stock (at the location, when one is given).
    #[param(value_type = Option<bool>, nullable)]
    in_stock: Option<String>,
    /// Items with this part number, ignoring case, spaces, dots and dashes: the duplicate check.
    #[param(nullable)]
    part_number: Option<String>,
    /// A column, or the column with a leading "-" for descending. By name by default; by manufacturer means by
    /// name within each manufacturer.
    #[param(schema_with = sorts)]
    sort: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    page: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    per_page: Option<String>,
}

#[laravel::input]
#[derive(ToSchema)]
pub struct ItemRequest {
    #[schema(value_type = String, required = true)]
    name: Option<String>,
    /// A unit's name from GET /api/units, or a new one, which is added to the list.
    #[schema(value_type = String, required = true)]
    unit: Option<String>,
    /// A category's name from GET /api/item-categories, or a new one, which is added to the list.
    category: Option<String>,
    #[schema(value_type = Option<String>, required = false)]
    manufacturer: Sometimes<Option<String>>,
    /// The number the part is ordered by, e.g. "1.2.3.4567".
    #[schema(value_type = String, required = true)]
    part_number: Option<String>,
    /// The shop's own code, unique among items.
    #[schema(value_type = Option<String>, required = false)]
    sku: Sometimes<Option<String>>,
    #[schema(value_type = Option<String>, required = false)]
    barcode: Sometimes<Option<String>>,
    /// Tool models the part fits, e.g. "DGA504, DGA506".
    #[schema(value_type = Option<String>, required = false)]
    compatible_models: Sometimes<Option<String>>,
    /// The selling price as typed; the other amount is derived at the business's VAT rate (PHP log 006).
    #[schema(value_type = Option<f64>)]
    price: Option<Value>,
    /// Whether `price` includes VAT.
    #[schema(value_type = bool, required = false)]
    price_includes_vat: Option<bool>,
    #[schema(value_type = Option<String>, required = false)]
    notes: Sometimes<Option<String>>,
}

impl ValidatesRequest for ItemRequest {
    /// Checked before validation, so a user who may not save items gets 403 rather than validation errors.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        match current(request).await? {
            Some(item) => request.can(ItemPolicy::update, &item).await,
            None => request.can(ItemPolicy::create, ()).await,
        }
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut sku = vec![v::max_length(50)];
        if let Some(Some(code)) = self.sku.present() {
            let mut taken = Item::query().filter(Item::deleted_at.is_null() & db::raw!("lower(sku) = lower({code})"));
            if let Some(item) = current(request).await? {
                taken = taken.filter(Item::id.ne(item.id));
            }
            if taken.exists().await? {
                sku.push(v::refuse(t("validation.unique")));
            }
        }

        let rules = rules
            .field("name", [v::required(), v::max_length(255)])
            .field("unit", [v::required(), v::max_length(20)])
            .field("category", [v::max_length(100)])
            .field("manufacturer", [v::max_length(100)])
            .field("part_number", [v::required(), v::max_length(100)])
            .field("sku", sku)
            .field("barcode", [v::max_length(50)])
            .field("compatible_models", [v::max_length(500)])
            .field(
                "price",
                [
                    v::numeric(),
                    v::at_least(0),
                    v::at_most("99999999.99"),
                    v::decimal_places(2),
                ],
            )
            .field("notes", [v::max_length(5000)]);

        Ok(v::labels_in(rules, "inventory.item", &FIELDS))
    }
}

const FIELDS: [&str; 11] = [
    "name",
    "unit",
    "category",
    "manufacturer",
    "part_number",
    "sku",
    "barcode",
    "compatible_models",
    "price",
    "price_includes_vat",
    "notes",
];

/// The item's columns from the form: the unit and category found or added by name, and both amounts of the price.
struct Fields {
    unit_id: u64,
    category_id: Option<u64>,
    price: Price,
}

impl ItemRequest {
    async fn fields(&self) -> laravel::Result<Fields> {
        let unit = Unit::find_or_add(self.unit.as_deref().expect("required")).await?;
        let category = match &self.category {
            Some(name) => Some(Category::find_or_add(name).await?.id),
            None => None,
        };
        let price = self.price.as_ref().and_then(decimal::of);
        let includes_vat = self.price_includes_vat.unwrap_or(false);

        Ok(Fields {
            unit_id: unit.id,
            category_id: category,
            price: Price::typed(price, includes_vat, &money::vat_rate().await?),
        })
    }
}

#[utoipa::path(
    get,
    path = "/items",
    operation_id = "items.index",
    tag = "Item",
    summary = "List items with their stock, paginated",
    params(ItemFilters),
    responses(
        (status = 200, description = "Paginated set of `ItemResource`", body = inline(Paginated<ItemResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ItemFilters>,
) -> laravel::Result<Json<Paginated<ItemResource>>> {
    user.authorize(ItemPolicy::view_any, ()).await?;

    let rules = Rules::new()
        .field("search", [v::max_length(100)])
        .field("category_id", [v::integer()])
        .field("location_id", [v::integer()])
        .field("in_stock", [v::boolean()])
        .field("part_number", [v::max_length(100)])
        .field("sort", [v::one_of(SORTS)])
        .field("page", [v::integer(), v::at_least(1)])
        .field("per_page", [v::integer(), v::at_least(1), v::at_most(100)]);
    let names = [
        "search",
        "category_id",
        "location_id",
        "in_stock",
        "part_number",
        "sort",
        "page",
        "per_page",
    ];
    v::check_query(&filters, v::labels(rules, &names)).await?;

    let location_id = number(&filters.location_id);
    let mut query = Item::query()
        .with((Item::unit, Item::category))
        .filter(Item::deleted_at.is_null());
    for word in search_text::words(filters.search.as_deref()) {
        query = query.filter(Item::search_text.contains(word));
    }
    if let Some(id) = number(&filters.category_id) {
        query = query.filter(Item::category_id.eq(id));
    }
    if matches!(filters.in_stock.as_deref().map(str::trim), Some("1" | "true")) {
        query = query.filter(db::raw!(AssertSqlSafe(format!("{} > 0", stock_of(location_id)))));
    }
    if let Some(part_number) = &filters.part_number {
        query = query.filter(Item::part_number_key.eq(search_text::compact(Some(part_number))));
    }
    for order in order(filters.sort.as_deref().unwrap_or("name"), location_id) {
        query = query.order_by(order);
    }

    let page = query.paginate(filters.per_page()).await?;
    let ids: Vec<u64> = page.items().iter().map(|item| item.id).collect();
    let stock = stock_by_item(&ids, location_id).await?;
    let reserved = reserved_by_item(&ids, location_id).await?;
    let zero = Decimal::from(0);

    Ok(Json(Paginated::new(page, |item| {
        let stock = stock.get(&item.id).unwrap_or(&zero);
        let reserved = reserved.get(&item.id).unwrap_or(&zero);
        ItemResource::listed(item, stock, reserved)
    })?))
}

#[utoipa::path(
    post,
    path = "/items",
    operation_id = "items.store",
    tag = "Item",
    summary = "Add an item. A new unit or category name is added to its list",
    request_body = ItemRequest,
    responses(
        (status = 200, description = "`ItemResource`", body = inline(Data<WithRelations<ItemResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(Valid(input): Valid<ItemRequest>) -> laravel::Result<Created<Data<WithRelations<ItemResource>>>> {
    let item = db::transaction(async |_| {
        let Fields {
            unit_id,
            category_id,
            price,
        } = input.fields().await?;

        create!(Item {
            name: input.name.clone().expect("required"),
            unit_id,
            category_id,
            manufacturer: sent(&input.manufacturer),
            part_number: input.part_number.clone().expect("required"),
            sku: sent(&input.sku),
            barcode: sent(&input.barcode),
            compatible_models: sent(&input.compatible_models),
            price_net: price.net,
            price_gross: price.gross,
            price_includes_vat: price.includes_vat,
            notes: sent(&input.notes),
        })
        .await
    })
    .await?;

    Ok(Created(Data::new(WithRelations(details(item.id).await?))))
}

#[utoipa::path(
    get,
    path = "/items/{item}",
    operation_id = "items.show",
    tag = "Item",
    summary = "Get an item, with its stock at each location, the work orders that reserve it and the last purchase price",
    params(("item" = i64, Path, description = "The item ID")),
    responses(
        (status = 200, description = "`ItemResource`", body = inline(Data<WithRelations<ItemResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Bound(Active(item)): Bound<Active<Item>>,
) -> laravel::Result<Json<Data<WithRelations<ItemResource>>>> {
    user.authorize(ItemPolicy::view, &item).await?;

    Ok(Json(Data::new(WithRelations(details(item.id).await?))))
}

#[utoipa::path(
    put,
    path = "/items/{item}",
    operation_id = "items.update",
    tag = "Item",
    summary = "Update an item. A new unit or category name is added to its list",
    params(("item" = i64, Path, description = "The item ID")),
    request_body = ItemRequest,
    responses(
        (status = 200, description = "`ItemResource`", body = inline(Data<WithRelations<ItemResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Bound(Active(mut item)): Bound<Active<Item>>,
    Valid(input): Valid<ItemRequest>,
) -> laravel::Result<Json<Data<WithRelations<ItemResource>>>> {
    db::transaction(async |_| {
        let Fields {
            unit_id,
            category_id,
            price,
        } = input.fields().await?;

        // as PHP's fill: what the request leaves out keeps its value, apart from the category and price
        let kept = |field: &Sometimes<Option<String>>, current: &Option<String>| {
            field.present().cloned().unwrap_or_else(|| current.clone())
        };
        update!(item {
            name: input.name.clone().expect("required"),
            unit_id,
            category_id,
            manufacturer: kept(&input.manufacturer, &item.manufacturer),
            part_number: input.part_number.clone().expect("required"),
            sku: kept(&input.sku, &item.sku),
            barcode: kept(&input.barcode, &item.barcode),
            compatible_models: kept(&input.compatible_models, &item.compatible_models),
            price_net: price.net,
            price_gross: price.gross,
            price_includes_vat: price.includes_vat,
            notes: kept(&input.notes, &item.notes),
        })
        .await
    })
    .await?;

    Ok(Json(Data::new(WithRelations(details(item.id).await?))))
}

#[utoipa::path(
    delete,
    path = "/items/{item}",
    operation_id = "items.destroy",
    tag = "Item",
    summary = "Archive an item. Refused while it has stock anywhere (a correction to zero comes first), or is reserved on an open work order",
    params(("item" = i64, Path, description = "The item ID")),
    responses(
        (status = 204, description = "No content"),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Bound(Active(mut item)): Bound<Active<Item>>,
) -> laravel::Result<NoContent> {
    user.authorize(ItemPolicy::delete, &item).await?;

    let in_stock = StockLevel::query()
        .filter(StockLevel::item_id.eq(item.id) & StockLevel::quantity.ne(Decimal::from(0)))
        .exists()
        .await?;
    if in_stock {
        invalid!(item => t("inventory.errors.archive_with_stock"));
    }
    let reserved = WorkOrderLine::query()
        .filter(WorkOrderLine::item_id.eq(item.id) & WorkOrderLine::reserving())
        .exists()
        .await?;
    if reserved {
        invalid!(item => t("inventory.errors.archive_reserved"));
    }

    update!(item {
        deleted_at: laravel::now()
    })
    .await?;

    Ok(NoContent)
}

/// The item with its stock, reserved and available at each location, the work orders that reserve it and the last
/// purchase.
async fn details(id: u64) -> laravel::Result<ItemResource> {
    let item = Item::query()
        .with((Item::unit, Item::category))
        .filter(Item::id.eq(id))
        .first_or_fail()
        .await?;
    let mut levels = StockLevel::query()
        .with(StockLevel::location)
        .filter(StockLevel::item_id.eq(id))
        .get()
        .await?;
    levels.sort_by_key(|level| (level.location.position, level.location.id));
    let lines = WorkOrderLine::query()
        .with(WorkOrderLine::order)
        .filter(WorkOrderLine::item_id.eq(id) & WorkOrderLine::reserving())
        .order_by(WorkOrderLine::id)
        .get()
        .await?;
    let last_purchase = StockMovement::query()
        .with(StockMovement::receipt.with(Receipt::supplier))
        .filter(
            StockMovement::item_id.eq(id)
                & StockMovement::r#type.eq(MovementType::Receipt)
                & StockMovement::unit_cost.is_not_null(),
        )
        .order_by(StockMovement::id.desc())
        .first()
        .await?;

    let outstanding = |line: &WorkOrderLine| &line.quantity - &line.consumed_quantity;
    let reserved_at = |location_id: u64| {
        lines
            .iter()
            .filter(|line| line.order.location_id == location_id)
            .fold(Decimal::from(0), |sum, line| sum + outstanding(line))
    };
    let stock_levels = levels
        .iter()
        .map(|level| {
            let reserved = reserved_at(level.location_id);
            StockAtLocation {
                location_id: level.location_id,
                location: level.location.name.clone(),
                quantity: money::text(&level.quantity, 3),
                available: money::text(&(&level.quantity - &reserved), 3),
                reserved: money::text(&reserved, 3),
            }
        })
        .collect();
    let reserved_by = lines
        .iter()
        .map(|line| Reservation {
            order_id: line.order_id,
            number: line.order.number.clone(),
            location_id: line.order.location_id,
            quantity: money::text(&outstanding(line), 3),
        })
        .collect();
    let last_purchase = last_purchase.map(|movement| LastPurchase {
        unit_cost: movement.unit_cost.as_ref().map(|cost| money::text(cost, 2)),
        supplier: movement
            .receipt
            .as_ref()
            .and_then(|receipt| receipt.supplier.as_ref())
            .map(|supplier| supplier.name.clone()),
        created_at: movement.created_at,
    });

    Ok(ItemResource {
        stock_levels: Some(stock_levels),
        reserved_by: Some(reserved_by),
        last_purchase: Some(last_purchase),
        ..ItemResource::from(item)
    })
}

fn sent(field: &Sometimes<Option<String>>) -> Option<String> {
    field.present().cloned().flatten()
}

/// The item's stock, at one location or all of them, as SQL for the item list's filter and order.
fn stock_of(location_id: Option<u64>) -> String {
    let location = location_id.map_or_else(String::new, |id| {
        format!(" and inventory.stock_levels.location_id = {id}")
    });

    format!(
        "(select coalesce(sum(quantity), 0) from inventory.stock_levels \
         where inventory.stock_levels.item_id = inventory.items.id{location})"
    )
}

#[derive(db::FromRow)]
struct Total {
    item_id: i64,
    total: Decimal,
}

async fn stock_by_item(ids: &[u64], location_id: Option<u64>) -> laravel::Result<HashMap<u64, Decimal>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let totals = match location_id {
        Some(location_id) => {
            db::query!(
                "select item_id, sum(quantity) as total from inventory.stock_levels \
                 where item_id in ({...ids}) and location_id = {location_id} group by item_id"
            )
            .select_as::<Total>()
            .await?
        }
        None => {
            db::query!(
                "select item_id, sum(quantity) as total from inventory.stock_levels \
                 where item_id in ({...ids}) group by item_id"
            )
            .select_as::<Total>()
            .await?
        }
    };

    Ok(by_item(totals))
}

/// What part lines on open work orders reserve, at one location or all of them (PHP log 019).
async fn reserved_by_item(ids: &[u64], location_id: Option<u64>) -> laravel::Result<HashMap<u64, Decimal>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let location = location_id.unwrap_or_default();
    let every_location = location_id.is_none();
    let totals = db::query!(
        "select work.order_lines.item_id, sum(work.order_lines.quantity - work.order_lines.consumed_quantity) as total \
         from work.order_lines \
         join work.orders on work.orders.id = work.order_lines.order_id \
         join work.statuses on work.statuses.id = work.orders.status_id \
         where work.order_lines.item_id in ({...ids}) and work.order_lines.kind = 'part' \
         and work.statuses.stage not in ('picked_up', 'cancelled') \
         and ({every_location} or work.orders.location_id = {location}) \
         group by work.order_lines.item_id"
    )
    .select_as::<Total>()
    .await?;

    Ok(by_item(totals))
}

fn by_item(totals: Vec<Total>) -> HashMap<u64, Decimal> {
    totals
        .into_iter()
        .map(|total| (total.item_id as u64, total.total))
        .collect()
}

/// A column, descending with a leading "-", then the id the same way. Stock is at the location, when one is given;
/// by manufacturer means by name within each manufacturer, with items without one last.
fn order(sort: &str, location_id: Option<u64>) -> Vec<Order> {
    let descending = sort.starts_with('-');
    let direction = |expression: String| {
        let order = db::raw!(AssertSqlSafe(expression));
        if descending { order.desc() } else { order.asc() }
    };
    let collated = |column: &str| format!(r#"inventory.items.{column} collate "{}""#, collation::current());

    let mut orders = match sort.trim_start_matches('-') {
        "manufacturer" => vec![
            db::raw!("inventory.items.manufacturer is null").asc(),
            direction(collated("manufacturer")),
            db::raw!(AssertSqlSafe(collated("name"))).asc(),
        ],
        "part_number" => vec![direction("inventory.items.part_number_key".to_owned())],
        "stock" => vec![direction(stock_of(location_id))],
        "created_at" => vec![direction("inventory.items.created_at".to_owned())],
        _ => vec![direction(collated("name"))],
    };
    orders.push(direction("inventory.items.id".to_owned()));

    orders
}

impl ItemFilters {
    fn per_page(&self) -> u64 {
        self.per_page
            .as_deref()
            .and_then(|number| number.trim().parse().ok())
            .unwrap_or(25)
    }
}

pub fn number(value: &Option<String>) -> Option<u64> {
    value.as_deref().and_then(|number| number.trim().parse().ok())
}

fn sorts() -> ObjectBuilder {
    ObjectBuilder::new()
        .schema_type(SchemaType::from_iter([Type::String, Type::Null]))
        .enum_values(Some(SORTS.into_iter().map(Some).chain([None])))
}

/// The item the route names, when it names one; an archived one is a 404.
pub async fn current(request: &Request) -> laravel::Result<Option<Item>> {
    if request.current_route().and_then(|route| route.param("item")).is_none() {
        return Ok(None);
    }

    let Active(item) = request.model::<Active<Item>>("item").await?;
    Ok(Some(item))
}
