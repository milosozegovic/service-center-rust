use laravel::db;
use laravel::http::Created;
use laravel::model::update;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{DatabaseRules, Rule, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;
use utoipa::openapi::schema::{ObjectBuilder, SchemaType, Type};
use utoipa::{IntoParams, ToSchema};

use crate::actions::work::{Accessory, Intake, create_work_order, save_accessories, sync_order_stock};
use crate::enums::work::WorkStage;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::work::WorkOrderResource;
use crate::http::resources::{Data, Paginated, WithRelations};
use crate::models::User;
use crate::models::core::Location;
use crate::models::crm::{Asset, Client};
use crate::models::work::{WorkOrder, WorkOrderAccessory, WorkOrderLine, WorkOrderStatusChange};
use crate::policies::work::WorkOrderPolicy;
use crate::support::search_text;
use crate::support::validation as v;

const SORTS: [&str; 4] = ["created_at", "-created_at", "number", "-number"];

#[laravel::query]
#[derive(Serialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct WorkOrderFilters {
    /// Words to find in the number, the fault, the client or the tool (e.g. its serial number).
    #[param(nullable)]
    search: Option<String>,
    /// Only work orders that aren't picked up or cancelled.
    #[param(value_type = Option<bool>, nullable)]
    open: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    status_id: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    client_id: Option<String>,
    #[param(value_type = Option<i64>, nullable)]
    asset_id: Option<String>,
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
pub struct WorkOrderRequest {
    #[schema(value_type = u64, required = true)]
    client_id: Option<u64>,
    /// One of the client's tools.
    #[schema(value_type = u64, required = true)]
    asset_id: Option<u64>,
    /// An active location, or the one the work order already has. Defaults to the first active location.
    #[schema(value_type = Option<u64>, required = false)]
    location_id: Sometimes<Option<u64>>,
    /// A user from GET /api/work-orders/assignees, or the one already assigned.
    #[schema(value_type = Option<u64>, required = false)]
    assigned_to: Sometimes<Option<u64>>,
    #[schema(value_type = String, required = true)]
    fault_description: Option<String>,
    #[schema(value_type = Option<String>, required = false)]
    visible_damage: Sometimes<Option<String>>,
    #[schema(value_type = Option<String>, required = false)]
    notes: Sometimes<Option<String>>,
    #[schema(value_type = bool, required = false)]
    under_warranty: Sometimes<bool>,
    /// Records when and by whom; informational only (PHP log 009).
    #[schema(value_type = bool, required = false)]
    client_approved: Option<bool>,
    #[schema(value_type = Option<Vec<AccessoryRequest>>, inline, required = false)]
    accessories: Option<Vec<AccessoryRequest>>,
}

#[laravel::input]
#[derive(ToSchema)]
pub struct AccessoryRequest {
    #[schema(value_type = String, required = true)]
    description: Option<String>,
    serial_number: Option<String>,
}

impl ValidatesRequest for WorkOrderRequest {
    /// Checked before validation, so a user who may not save work orders gets 403 rather than validation errors.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        match current(request).await? {
            Some(order) => request.can(WorkOrderPolicy::update, &order).await,
            None => request.can(WorkOrderPolicy::create, ()).await,
        }
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let order = current(request).await?;
        let mut usable_location = Location::archived_at.is_null();
        let mut assignable = User::assignable();
        if let Some(order) = &order {
            usable_location |= Location::id.eq(order.location_id);
            if let Some(assigned) = order.assigned_to {
                assignable |= User::id.eq(assigned);
            }
        }

        let mut rules =
            rules
                .field(
                    "client_id",
                    (
                        v::required(),
                        v::exists(Rule::exists(Client::id).filter(Client::deleted_at.is_null())),
                    ),
                )
                .field(
                    "asset_id",
                    (
                        v::required(),
                        v::exists(Rule::exists(Asset::id).filter(
                            Asset::deleted_at.is_null() & Asset::client_id.eq(self.client_id.unwrap_or_default()),
                        )),
                    ),
                )
                .field(
                    "location_id",
                    [v::exists(Rule::exists(Location::id).filter(usable_location))],
                )
                .field("assigned_to", [v::exists(Rule::exists(User::id).filter(assignable))])
                .field("fault_description", [v::required(), v::max_length(2000)])
                .field("visible_damage", [v::max_length(2000)])
                .field("notes", [v::max_length(5000)])
                .field("accessories", [v::max_items(30)]);
        rules = v::labels_in(rules, "work.order", &FIELDS);

        for index in 0..self.accessories.as_ref().map_or(0, Vec::len) {
            let [description, serial_number] =
                ["description", "serial_number"].map(|field| format!("accessories.{index}.{field}"));
            rules = rules
                .field(description.clone(), [v::required(), v::max_length(255)])
                .field(serial_number.clone(), [v::max_length(100)])
                .nullable(serial_number.clone())
                .label(description, v::attribute_in("work.order", "accessories.*.description"))
                .label(
                    serial_number,
                    v::attribute_in("work.order", "accessories.*.serial_number"),
                );
        }

        Ok(rules)
    }
}

const FIELDS: [&str; 10] = [
    "client_id",
    "asset_id",
    "location_id",
    "assigned_to",
    "fault_description",
    "visible_damage",
    "notes",
    "under_warranty",
    "client_approved",
    "accessories",
];

impl WorkOrderRequest {
    fn accessories(&self) -> Vec<Accessory> {
        self.accessories
            .iter()
            .flatten()
            .map(|accessory| Accessory {
                description: accessory.description.clone().unwrap_or_default(),
                serial_number: accessory.serial_number.clone(),
            })
            .collect()
    }
}

#[utoipa::path(
    get,
    path = "/work-orders",
    operation_id = "work-orders.index",
    tag = "WorkOrder",
    summary = "List work orders, paginated",
    params(WorkOrderFilters),
    responses(
        (status = 200, description = "Paginated set of `WorkOrderResource`", body = inline(Paginated<WithRelations<WorkOrderResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<WorkOrderFilters>,
) -> laravel::Result<Json<Paginated<WithRelations<WorkOrderResource>>>> {
    user.authorize(WorkOrderPolicy::view_any, ()).await?;

    let rules = Rules::new()
        .field("search", [v::max_length(100)])
        .field("open", [v::boolean()])
        .field("status_id", [v::integer()])
        .field("client_id", [v::integer()])
        .field("asset_id", [v::integer()])
        .field("sort", [v::one_of(SORTS)])
        .field("page", [v::integer(), v::at_least(1)])
        .field("per_page", [v::integer(), v::at_least(1), v::at_most(100)]);
    let names = [
        "search",
        "open",
        "status_id",
        "client_id",
        "asset_id",
        "sort",
        "page",
        "per_page",
    ];
    v::check_query(&filters, v::labels(rules, &names)).await?;

    let mut query = WorkOrder::query().with((
        WorkOrder::client,
        WorkOrder::asset.with(Asset::asset_type),
        WorkOrder::status,
        WorkOrder::assignee,
    ));
    // a word may be in the number or fault, the client, or the tool, archived ones included
    for word in search_text::words(filters.search.as_deref()) {
        let pattern = format!("%{word}%");
        query = query.filter(
            WorkOrder::search_text.contains(&word)
                | db::raw!(
                    "exists (select 1 from crm.clients where crm.clients.id = work.orders.client_id \
                     and crm.clients.search_text like {pattern})"
                )
                | db::raw!(
                    "exists (select 1 from crm.assets where crm.assets.id = work.orders.asset_id \
                     and crm.assets.search_text like {pattern})"
                ),
        );
    }
    if matches!(filters.open.as_deref().map(str::trim), Some("1" | "true")) {
        query = query.filter(in_stages(&OPEN));
    }
    if let Some(id) = number(&filters.status_id) {
        query = query.filter(WorkOrder::status_id.eq(id));
    }
    if let Some(id) = number(&filters.client_id) {
        query = query.filter(WorkOrder::client_id.eq(id));
    }
    if let Some(id) = number(&filters.asset_id) {
        query = query.filter(WorkOrder::asset_id.eq(id));
    }

    // the number in the order numbers were given, which is the id's
    let sort = filters.sort.as_deref().unwrap_or("-created_at");
    let query = match (sort.trim_start_matches('-') == "number", sort.starts_with('-')) {
        (true, true) => query.order_by(WorkOrder::id.desc()),
        (true, false) => query.order_by(WorkOrder::id.asc()),
        (false, true) => query
            .order_by(WorkOrder::created_at.desc())
            .order_by(WorkOrder::id.desc()),
        (false, false) => query
            .order_by(WorkOrder::created_at.asc())
            .order_by(WorkOrder::id.asc()),
    };
    let page = query.paginate(number(&filters.per_page).unwrap_or(25)).await?;

    Ok(Json(Paginated::new(page, |order| WithRelations(order.into()))?))
}

#[utoipa::path(
    post,
    path = "/work-orders",
    operation_id = "work-orders.store",
    tag = "WorkOrder",
    summary = "Take a tool in: numbers the work order and gives it the first \"received\" status",
    request_body = WorkOrderRequest,
    responses(
        (status = 200, description = "`WorkOrderResource`", body = inline(Data<WorkOrderResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<WorkOrderRequest>,
) -> laravel::Result<Created<Data<WorkOrderResource>>> {
    let accessories = input.accessories();
    let intake = Intake {
        client_id: input.client_id.expect("required"),
        asset_id: input.asset_id.expect("required"),
        location_id: input.location_id.present().copied().flatten(),
        assigned_to: input.assigned_to.present().copied().flatten(),
        fault_description: input.fault_description.expect("required"),
        visible_damage: input.visible_damage.present().cloned().flatten(),
        notes: input.notes.present().cloned().flatten(),
        under_warranty: input.under_warranty.present().copied().unwrap_or(false),
    };
    let mut order = create_work_order(intake, accessories, Some(user.id)).await?;

    if input.client_approved == Some(true) {
        update!(order {
            client_approved_at: laravel::now(),
            client_approved_by: Some(user.id)
        })
        .await?;
    }

    Ok(Created(Data::new(details(order).await?)))
}

#[utoipa::path(
    get,
    path = "/work-orders/{workOrder}",
    operation_id = "work-orders.show",
    tag = "WorkOrder",
    summary = "Get a work order, with its accessories and status history",
    params(("workOrder" = i64, Path, description = "The work order ID")),
    responses(
        (status = 200, description = "`WorkOrderResource`", body = inline(Data<WorkOrderResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
    ),
)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Bound(order): Bound<WorkOrder>,
) -> laravel::Result<Json<Data<WorkOrderResource>>> {
    user.authorize(WorkOrderPolicy::view, &order).await?;

    Ok(Json(Data::new(details(order).await?)))
}

#[utoipa::path(
    put,
    path = "/work-orders/{workOrder}",
    operation_id = "work-orders.update",
    tag = "WorkOrder",
    summary = "Update a work order's intake data, accessories, technician and client approval. Statuses change through POST /api/work-orders/{id}/status, and lines through /api/work-orders/{id}/lines",
    params(("workOrder" = i64, Path, description = "The work order ID")),
    request_body = WorkOrderRequest,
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
    Bound(mut order): Bound<WorkOrder>,
    Valid(input): Valid<WorkOrderRequest>,
) -> laravel::Result<Json<Data<WorkOrderResource>>> {
    let accessories = input.accessories();
    let location_id = input
        .location_id
        .present()
        .copied()
        .flatten()
        .unwrap_or(order.location_id);
    let moved = location_id != order.location_id;
    let approved = input.client_approved == Some(true);
    let (approved_at, approved_by) = match (approved, order.client_approved_at.is_some()) {
        (true, false) => (Some(laravel::now().timestamp()), Some(user.id)),
        (false, _) => (None, None),
        (true, true) => (order.client_approved_at, order.client_approved_by),
    };

    db::transaction(async |_| {
        update!(order {
            client_id: input.client_id.expect("required"),
            asset_id: input.asset_id.expect("required"),
            location_id: location_id,
            assigned_to: input.assigned_to.present().copied().unwrap_or(order.assigned_to),
            fault_description: input.fault_description.clone().expect("required"),
            visible_damage: input
                .visible_damage
                .present()
                .cloned()
                .unwrap_or(order.visible_damage.clone()),
            notes: input.notes.present().cloned().unwrap_or(order.notes.clone()),
            under_warranty: input.under_warranty.present().copied().unwrap_or(order.under_warranty),
            client_approved_at: approved_at,
            client_approved_by: approved_by,
        })
        .await?;

        WorkOrderAccessory::query()
            .filter(WorkOrderAccessory::order_id.eq(order.id))
            .delete()
            .await?;
        save_accessories(order.id, accessories).await?;

        // parts reserved or used at the old location move to the new one
        if moved {
            sync_order_stock(&order, Some(user.id)).await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(Data::new(details(order).await?)))
}

/// Everything the work order's page shows.
pub async fn details(mut order: WorkOrder) -> laravel::Result<WorkOrderResource> {
    order
        .load((
            WorkOrder::client,
            WorkOrder::asset.with(Asset::asset_type),
            WorkOrder::status,
            WorkOrder::assignee,
            WorkOrder::client_approver,
            WorkOrder::creator,
        ))
        .await?;
    order
        .load((
            WorkOrder::accessories.query(|accessories| {
                accessories
                    .order_by(WorkOrderAccessory::position)
                    .order_by(WorkOrderAccessory::id)
            }),
            WorkOrder::status_changes
                .query(|changes| {
                    changes
                        .order_by(WorkOrderStatusChange::created_at.desc())
                        .order_by(WorkOrderStatusChange::id.desc())
                })
                .with((
                    WorkOrderStatusChange::from,
                    WorkOrderStatusChange::to,
                    WorkOrderStatusChange::user,
                )),
            WorkOrder::lines
                .query(|lines| lines.order_by(WorkOrderLine::position).order_by(WorkOrderLine::id))
                .with(WorkOrderLine::item.with(crate::models::inventory::Item::unit)),
        ))
        .await?;

    Ok(order.into())
}

/// Not yet picked up or cancelled.
const OPEN: [WorkStage; 5] = [
    WorkStage::Received,
    WorkStage::InProgress,
    WorkStage::WaitingForParts,
    WorkStage::WaitingForClient,
    WorkStage::Done,
];

/// Work orders whose status is in one of these stages.
pub fn in_stages(stages: &[WorkStage]) -> impl db::IntoCondition {
    let stages: Vec<String> = stages
        .iter()
        .filter_map(|stage| serde_json::to_value(stage).ok()?.as_str().map(str::to_owned))
        .collect();

    db::raw!(
        "exists (select 1 from work.statuses where work.statuses.id = work.orders.status_id \
         and work.statuses.stage in ({...stages}))"
    )
}

/// The work order the route names, when it names one.
async fn current(request: &Request) -> laravel::Result<Option<WorkOrder>> {
    if request
        .current_route()
        .and_then(|route| route.param("work_order"))
        .is_none()
    {
        return Ok(None);
    }

    Ok(Some(request.model("work_order").await?))
}

fn number(text: &Option<String>) -> Option<u64> {
    text.as_deref().and_then(|text| text.trim().parse().ok())
}

fn sorts() -> ObjectBuilder {
    ObjectBuilder::new()
        .schema_type(SchemaType::from_iter([Type::String, Type::Null]))
        .enum_values(Some(SORTS.into_iter().map(Some).chain([None])))
}
