use laravel::prelude::*;

use crate::http::openapi::{AuthenticationException, AuthorizationException};
use crate::http::resources::Data;
use crate::http::resources::work::WorkOrderStatusResource;
use crate::models::User;
use crate::models::work::WorkOrderStatus;
use crate::policies::work::WorkOrderPolicy;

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

    let statuses = WorkOrderStatus::query()
        .order_by(WorkOrderStatus::position)
        .order_by(WorkOrderStatus::id)
        .get()
        .await?;

    Ok(Json(Data::new(
        statuses.iter().map(WorkOrderStatusResource::from).collect(),
    )))
}
