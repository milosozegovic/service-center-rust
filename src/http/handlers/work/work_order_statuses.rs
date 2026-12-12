use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use utoipa::ToSchema;

use crate::actions::core::{last_position, reorder};
use crate::enums::work::{StatusColor, WorkStage};
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::work::WorkOrderStatusResource;
use crate::models::User;
use crate::models::archivable::archived_at;
use crate::models::work::WorkOrderStatus;
use crate::policies::core::SettingsPolicy;
use crate::policies::work::WorkOrderPolicy;
use crate::support::lang::t;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct WorkOrderStatusRequest {
    #[schema(value_type = String, required = true)]
    name: Option<String>,
    /// What the status means to the app, e.g. picked_up and cancelled close a work order.
    #[schema(value_type = WorkStage, required = true)]
    stage: Option<String>,
    #[schema(value_type = StatusColor, required = true)]
    color: Option<String>,
    /// An archived status isn't offered any more; work orders that have it keep it. Ignored when adding one.
    #[schema(value_type = bool, required = false)]
    archived: Option<bool>,
}

impl ValidatesRequest for WorkOrderStatusRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let status = current(request).await?;
        let mut others = WorkOrderStatus::query();
        if let Some(status) = &status {
            others = others.filter(WorkOrderStatus::id.ne(status.id));
        }
        let names = others.pluck(WorkOrderStatus::name).await?;
        let stages = v::values_of(WorkStage::ALL);
        let colors = v::values_of(StatusColor::ALL);

        let mut rules = rules
            .field(
                "name",
                [
                    v::required(),
                    v::max_length(100),
                    v::unique_name(names.iter().map(String::as_str)),
                ],
            )
            .field(
                "stage",
                [v::required(), v::enum_value(stages.iter().map(String::as_str))],
            )
            .field(
                "color",
                [v::required(), v::enum_value(colors.iter().map(String::as_str))],
            );

        // intake gives a new work order the first active "received" status, so one has to remain
        if let Some(status) =
            status.filter(|status| status.archived_at.is_none() && status.stage == WorkStage::Received)
        {
            let archiving = self.archived == Some(true);
            let leaving = self.stage.as_deref() != Some("received");
            let others_remain = WorkOrderStatus::query()
                .filter(
                    WorkOrderStatus::archived_at.is_null()
                        & WorkOrderStatus::stage.eq(WorkStage::Received)
                        & WorkOrderStatus::id.ne(status.id),
                )
                .exists()
                .await?;

            if (archiving || leaving) && !others_remain {
                let field = if archiving { "archived" } else { "stage" };
                rules = rules.field(field, [v::refuse(t("work.errors.last_received"))]);
            }
        }

        Ok(v::labels_in(
            rules,
            "work.status",
            &["name", "stage", "color", "archived"],
        ))
    }
}

#[laravel::input]
#[derive(ToSchema)]
pub struct WorkOrderStatusOrder {
    /// Status ids in the new order.
    #[schema(value_type = Vec<u64>, required = true)]
    ids: Option<Vec<u64>>,
}

impl ValidatesRequest for WorkOrderStatusOrder {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(SettingsPolicy::manage, ()).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules
            .field("ids", [v::required()])
            .each_value("ids", (v::distinct(), v::exists(Rule::exists(WorkOrderStatus::id))));

        Ok(v::labels(rules, &["ids"]))
    }
}

#[utoipa::path(
    get,
    path = "/work-order-statuses",
    operation_id = "work-order-statuses.index",
    tag = "WorkOrderStatus",
    summary = "List the statuses in the business's order, archived ones included",
    responses(
        (status = 200, description = "Array of `WorkOrderStatusResource`", body = inline(Data<Vec<WorkOrderStatusResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Json<Data<Vec<WorkOrderStatusResource>>>> {
    user.authorize(WorkOrderPolicy::view_any, ()).await?;

    Ok(Json(Data::new(all().await?)))
}

#[utoipa::path(
    post,
    path = "/work-order-statuses",
    operation_id = "work-order-statuses.store",
    tag = "WorkOrderStatus",
    summary = "Add a status, last in the list",
    request_body = WorkOrderStatusRequest,
    responses(
        (status = 200, description = "`WorkOrderStatusResource`", body = inline(Data<WorkOrderStatusResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(
    Valid(input): Valid<WorkOrderStatusRequest>,
) -> laravel::Result<Created<Data<WorkOrderStatusResource>>> {
    let (stage, color) = input.stage_and_color()?;
    let status = create!(WorkOrderStatus {
        name: input.name.expect("required"),
        stage: stage,
        color: color,
        position: last_position("work.statuses").await?,
    })
    .await?;

    Ok(Created(Data::new((&status).into())))
}

#[utoipa::path(
    put,
    path = "/work-order-statuses/{workOrderStatus}",
    operation_id = "work-order-statuses.update",
    tag = "WorkOrderStatus",
    summary = "Update a status, or archive or restore it. One active status in the \"received\" stage stays",
    params(("workOrderStatus" = i64, Path, description = "The work order status ID")),
    request_body = WorkOrderStatusRequest,
    responses(
        (status = 200, description = "`WorkOrderStatusResource`", body = inline(Data<WorkOrderStatusResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Bound(mut status): Bound<WorkOrderStatus>,
    Valid(input): Valid<WorkOrderStatusRequest>,
) -> laravel::Result<Json<Data<WorkOrderStatusResource>>> {
    let (stage, color) = input.stage_and_color()?;
    let archived = match input.archived {
        Some(archived) => archived_at(status.archived_at, archived),
        None => status.archived_at,
    };
    update!(status {
        name: input.name.expect("required"),
        stage: stage,
        color: color,
        archived_at: archived,
    })
    .await?;

    Ok(Json(Data::new((&status).into())))
}

#[utoipa::path(
    put,
    path = "/work-order-statuses/order",
    operation_id = "work-order-statuses.order",
    tag = "WorkOrderStatus",
    summary = "Put the statuses in a new order, the order the status selector shows",
    request_body = inline(WorkOrderStatusOrder),
    responses(
        (status = 200, description = "Array of `WorkOrderStatusResource`", body = inline(Data<Vec<WorkOrderStatusResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn order(
    Valid(input): Valid<WorkOrderStatusOrder>,
) -> laravel::Result<Json<Data<Vec<WorkOrderStatusResource>>>> {
    reorder("work.statuses", &input.ids.unwrap_or_default()).await?;

    Ok(Json(Data::new(all().await?)))
}

impl WorkOrderStatusRequest {
    fn stage_and_color(&self) -> laravel::Result<(WorkStage, StatusColor)> {
        Ok((
            serde_json::from_value(self.stage.clone().into())?,
            serde_json::from_value(self.color.clone().into())?,
        ))
    }
}

async fn all() -> laravel::Result<Vec<WorkOrderStatusResource>> {
    let statuses = WorkOrderStatus::query()
        .order_by(WorkOrderStatus::position)
        .order_by(WorkOrderStatus::id)
        .get()
        .await?;

    Ok(statuses.iter().map(WorkOrderStatusResource::from).collect())
}

async fn current(request: &Request) -> laravel::Result<Option<WorkOrderStatus>> {
    if request
        .current_route()
        .and_then(|route| route.param("work_order_status"))
        .is_none()
    {
        return Ok(None);
    }

    Ok(Some(request.model("work_order_status").await?))
}
