use laravel::prelude::*;

use crate::http::openapi::{AuthenticationException, AuthorizationException};
use crate::http::resources::Data;
use crate::http::resources::work::AssigneeResource;
use crate::models::User;
use crate::policies::work::WorkOrderPolicy;

#[utoipa::path(
    get,
    path = "/work-orders/assignees",
    operation_id = "work-orders.assignees",
    tag = "WorkOrderAssignee",
    summary = "The users a work order can be assigned to",
    responses(
        (status = 200, description = "Array of `AssigneeResource`", body = inline(Data<Vec<AssigneeResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<Vec<AssigneeResource>>>> {
    user.authorize(WorkOrderPolicy::view_any, ()).await?;

    let users = User::query()
        .filter(User::assignable())
        .order_by(User::name)
        .get()
        .await?;

    Ok(Json(Data::new(users.into_iter().map(AssigneeResource::from).collect())))
}
