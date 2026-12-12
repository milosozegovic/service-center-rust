use laravel::prelude::*;

use crate::http::openapi::AuthenticationException;
use crate::http::resources::{Data, UserResource};
use crate::models::User;

#[utoipa::path(
    get,
    path = "/user",
    summary = "The signed-in user, with their roles and permissions",
    responses(
        (status = 200, description = "`UserResource`", body = inline(Data<UserResource>)),
        (status = 401, response = AuthenticationException),
    ),
)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<UserResource>>> {
    Ok(Json(Data::new(UserResource::load(user).await?)))
}
