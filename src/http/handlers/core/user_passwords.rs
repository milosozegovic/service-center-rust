use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};

use crate::http::openapi::AuthenticationException;
use crate::models::User;
use crate::support::lang::t;
use crate::support::validation as v;

#[laravel::input]
pub struct UpdatePassword {
    current_password: Option<Password>,
    password: Option<Password>,
}

impl ValidatesRequest for UpdatePassword {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mismatch = t("The provided password does not match your current password.");

        Ok(rules
            .field(
                "current_password",
                [v::required(), v::current_password().message(mismatch)],
            )
            .field("password", [v::required(), v::min_length(8), v::confirmed()])
            .label("current_password", v::attribute("current_password"))
            .label("password", v::attribute("password")))
    }
}

#[utoipa::path(
    put,
    path = "/user/password",
    operation_id = "user-password.update",
    summary = "Update the user's password",
    responses((status = 200, body = Object), (status = 401, response = AuthenticationException)),
)]
/// Your own session continues; your other sessions and remember-me cookies end (PHP log 017). The answer is Fortify's
/// empty JSON string.
pub async fn update(auth: Auth<User>, Valid(input): Valid<UpdatePassword>) -> laravel::Result<Json<&'static str>> {
    auth.update_password(&input.password.expect("required")).await?;

    Ok(Json(""))
}
