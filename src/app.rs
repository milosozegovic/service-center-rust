use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::{PreventRequestForgery, SecurityHeaders};
use laravel::prelude::*;
use laravel::session::StartSession;
use laravel::validation::InvalidInput;
use laravel::{Application, model};
use serde_json::json;

use crate::config::proxies::Proxies;
use crate::http::error_pages;
use crate::http::middleware::{ensure_user_is_active, security_headers, set_language, while_down};
use crate::models::User;
use crate::routes;
use crate::support::validation;

laravel::db::migrations!(pub(crate) fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = config.section::<Proxies>();
            if !proxies.trusted.is_empty() {
                middleware.trust_proxies(proxies.trusted.iter().map(|proxy| proxy.trim()));
            }

            // first, so error responses get the headers too, and maintenance's 503 right after them
            middleware
                .remove::<SecurityHeaders>()
                .prepend(while_down)
                .prepend(security_headers);

            middleware.web(|web| {
                web.append(ensure_user_is_active).append(set_language);
            });

            // the SPA's API, like Sanctum's stateful API: the session cookie and CSRF, and JSON for every answer
            middleware.api(|api| {
                api.append(EncryptCookies::default())
                    .append(StartSession)
                    .append(PreventRequestForgery::new())
                    .append(ensure_user_is_active)
                    .append(set_language);
            });
        })
        .with_errors(|errors, _| {
            // Laravel's 422 body, in the request's language
            errors.render(|invalid: &InvalidInput, request, status| {
                let errors = validation::without_repeats(invalid);
                let message = validation::summary(&errors).filter(|_| request.expects_json())?;

                Some((status, Json(json!({ "message": message, "errors": errors }))).into_response())
            });
            errors.respond(|response, _error, request| error_pages::localize(response, request));
        })
}

pub fn create() -> Application {
    configure().create()
}
