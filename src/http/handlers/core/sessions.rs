use laravel::auth::Auth;
use laravel::hash::{self, Password};
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{Rules, ValidatesRequest, invalid};
use serde_json::{Value, json};
use utoipa::ToSchema;

use crate::http::openapi::{AuthenticationException, ValidationException};
use crate::models::User;
use crate::support::lang::t;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
#[schema(as = LoginRequest, title = "LoginRequest")]
pub struct Login {
    #[schema(value_type = String, required = true)]
    login: Option<String>,
    #[schema(value_type = String, required = true)]
    password: Option<Password>,
    #[serde(default)]
    #[schema(value_type = String, required = false)]
    remember: bool,
}

impl ValidatesRequest for Login {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules
            .field("login", [v::required()])
            .field("password", [v::required()])
            .label("login", v::attribute("login"))
            .label("password", v::attribute("password")))
    }
}

#[utoipa::path(
    post,
    path = "/login",
    operation_id = "login.store",
    summary = "Attempt to authenticate a new session",
    request_body = Login,
    responses((status = 200, body = Value), (status = 422, response = ValidationException)),
)]
/// Signing in as Fortify did it for the PHP version (ideas/006). Every attempt counts against the limit, as with
/// Fortify's `throttle:login`, and a deactivated user gets the same answer as a wrong password.
pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Json<Value>> {
    rate_limit::attempt(&throttle_key(&request), Limit::per_minute(5)).await??;

    let input: Login = request.validate().await?;
    let login = input.login.expect("required").to_lowercase();
    let password = input.password.expect("required");

    let user = User::query()
        .filter(User::email.eq(&login) | User::username.eq(&login))
        .first()
        .await?
        .filter(User::is_active);

    let user = match user {
        Some(user) if hash::check(&password, &user.password).await => user,
        _ => invalid!(login => t("auth.failed")),
    };

    auth.login(&user).remember(input.remember).await?;

    Ok(Json(json!({ "two_factor": false })))
}

#[utoipa::path(
    post,
    path = "/logout",
    operation_id = "logout",
    summary = "Destroy an authenticated session",
    responses((status = 200, body = Object), (status = 401, response = AuthenticationException)),
)]
pub async fn destroy(auth: Auth<User>) -> laravel::Result<NoContent> {
    auth.logout().await?;

    Ok(NoContent)
}

#[laravel::input]
struct ThrottledLogin {
    login: Option<String>,
}

/// The login as typed, lowercased, and the address it came from.
fn throttle_key(request: &Request) -> String {
    let login = request.parse::<ThrottledLogin>().ok().and_then(|input| input.login);

    format!("login:{}|{}", login.unwrap_or_default().to_lowercase(), request.ip())
}
