use laravel::db;
use laravel::prelude::*;
use serde::{Serialize, Serializer};
use utoipa::ToSchema;
use utoipa::openapi::Ref;
use utoipa::openapi::schema::ArrayBuilder;

use super::work_orders::in_stages;
use crate::enums::work::{LineKind, WorkStage};
use crate::http::openapi::{AuthenticationException, AuthorizationException};
use crate::http::resources::work::WorkOrderResource;
use crate::http::resources::{WithRelations, with_relations};
use crate::models::User;
use crate::models::crm::Asset;
use crate::models::inventory::Item;
use crate::models::work::{WorkOrder, WorkOrderLine};
use crate::policies::work::WorkOrderPolicy;

#[derive(Serialize, ToSchema)]
pub struct SummaryResponse {
    #[schema(inline)]
    data: Summary,
}

#[derive(Serialize, ToSchema)]
pub struct Summary {
    #[schema(value_type = std::collections::HashMap<String, u64>)]
    stages: Stages,
    /// Work orders in the "waiting for parts" stage or with ordered parts, not yet done: those with arrived parts
    /// first, then overdue ones, then the longest waiting (PHP log 019).
    #[schema(schema_with = listed)]
    waiting_for_parts: Vec<WithRelations<WorkOrderResource>>,
    /// Done but not picked up, longest waiting first.
    ready_for_pickup: Vec<WorkOrderResource>,
}

/// Open work orders per stage, every stage in its order.
struct Stages(Vec<(WorkStage, u64)>);

impl Serialize for Stages {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(stage, total)| (stage, total)))
    }
}

#[derive(db::FromRow)]
struct StageCount {
    stage: WorkStage,
    total: i64,
}

#[utoipa::path(
    get,
    path = "/work-orders/summary",
    operation_id = "work-orders.summary",
    tag = "WorkOrderSummary",
    summary = "The dashboard's numbers: open work orders per stage, and the two longest-waiting lists",
    responses(
        (status = 200, body = inline(SummaryResponse)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<SummaryResponse>> {
    user.authorize(WorkOrderPolicy::view_any, ()).await?;

    let counts = db::query!(
        "select work.statuses.stage, count(*) as total from work.orders \
         join work.statuses on work.statuses.id = work.orders.status_id group by work.statuses.stage"
    )
    .select_as::<StageCount>()
    .await?;
    let stages = WorkStage::ALL
        .into_iter()
        .map(|stage| {
            let total = counts
                .iter()
                .find(|count| count.stage == stage)
                .map_or(0, |count| count.total);
            (stage, total as u64)
        })
        .collect();

    let ready_for_pickup = WorkOrder::query()
        .with((
            WorkOrder::client,
            WorkOrder::asset.with(Asset::asset_type),
            WorkOrder::status,
        ))
        .filter(in_stages(&[WorkStage::Done]))
        .order_by(WorkOrder::status_changed_at)
        .limit(10)
        .get()
        .await?;

    Ok(Json(SummaryResponse {
        data: Summary {
            stages: Stages(stages),
            waiting_for_parts: waiting_for_parts().await?,
            ready_for_pickup: ready_for_pickup.into_iter().map(WorkOrderResource::from).collect(),
        },
    }))
}

async fn waiting_for_parts() -> laravel::Result<Vec<WithRelations<WorkOrderResource>>> {
    let orders = WorkOrder::query()
        .with((
            WorkOrder::client,
            WorkOrder::asset.with(Asset::asset_type),
            WorkOrder::status,
            WorkOrder::lines
                .query(|lines| {
                    lines
                        .filter(WorkOrderLine::kind.eq(LineKind::Part) & WorkOrderLine::ordered_at.is_not_null())
                        .order_by(WorkOrderLine::ordered_at)
                        .order_by(WorkOrderLine::id)
                })
                .with(WorkOrderLine::item.with(Item::unit)),
        ))
        .filter(in_stages(&[
            WorkStage::Received,
            WorkStage::InProgress,
            WorkStage::WaitingForParts,
            WorkStage::WaitingForClient,
        ]))
        .filter(db::raw!(
            "(exists (select 1 from work.statuses where work.statuses.id = work.orders.status_id \
             and work.statuses.stage = 'waiting_for_parts') \
             or exists (select 1 from work.order_lines where work.order_lines.order_id = work.orders.id \
             and work.order_lines.kind = 'part' and work.order_lines.ordered_at is not null))"
        ))
        .get()
        .await?;

    let today = laravel::time::today();
    let mut orders: Vec<(_, WorkOrder)> = orders
        .into_iter()
        .map(|order| {
            let parts: &[WorkOrderLine] = &order.lines;
            let arrived = parts.iter().any(|line| line.arrived_at.is_some());
            let overdue = parts
                .iter()
                .any(|line| line.arrived_at.is_none() && line.expected_on.is_some_and(|expected| expected < today));
            let waiting_since = parts
                .iter()
                .filter_map(|line| line.ordered_at)
                .min()
                .unwrap_or(order.status_changed_at);

            ((!arrived, !overdue, waiting_since), order)
        })
        .collect();
    orders.sort_by_key(|(key, _)| *key);

    Ok(orders
        .into_iter()
        .take(10)
        .map(|(_, order)| WithRelations(WorkOrderResource::with_ordered_parts(order)))
        .collect())
}

fn listed() -> ArrayBuilder {
    ArrayBuilder::new().items(with_relations(Ref::from_schema_name("WorkOrderResource")))
}
