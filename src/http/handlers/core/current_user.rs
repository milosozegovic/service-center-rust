use laravel::prelude::*;

use crate::http::resources::{Data, UserResource};
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<UserResource>>> {
    Ok(Json(Data::new(UserResource::load(user).await?)))
}
