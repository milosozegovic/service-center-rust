use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest};
use utoipa::ToSchema;

use super::work_orders::details;
use crate::actions::work::change_work_order_status;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::work::WorkOrderResource;
use crate::models::User;
use crate::models::work::{WorkOrder, WorkOrderStatus};
use crate::policies::work::WorkOrderPolicy;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct StatusChange {
    /// An active status.
    #[schema(value_type = u64, required = true)]
    status_id: Option<u64>,
}

impl ValidatesRequest for StatusChange {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let order: WorkOrder = request.model("work_order").await?;

        request.can(WorkOrderPolicy::update, &order).await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let rules = rules.field(
            "status_id",
            (
                v::required(),
                v::exists(Rule::exists(WorkOrderStatus::id).filter(WorkOrderStatus::archived_at.is_null())),
            ),
        );

        Ok(v::labels_in(rules, "work.order", &["status_id"]))
    }
}

#[utoipa::path(
    post,
    path = "/work-orders/{workOrder}/status",
    operation_id = "work-orders.status",
    tag = "ChangeWorkOrderStatus",
    summary = "Move a work order to another status. The change is recorded in its history",
    params(("workOrder" = i64, Path, description = "The work order ID")),
    request_body = inline(StatusChange),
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
    Bound(mut order): Bound<WorkOrder>,
    Valid(input): Valid<StatusChange>,
) -> laravel::Result<Json<Data<WorkOrderResource>>> {
    let status = WorkOrderStatus::find_or_fail(input.status_id.expect("required")).await?;
    change_work_order_status(&mut order, &status, Some(user.id)).await?;

    Ok(Json(Data::new(details(order).await?)))
}
