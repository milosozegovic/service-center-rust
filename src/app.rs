use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::PreventRequestForgery;
use laravel::session::StartSession;
use laravel::{Application, model};

use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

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
        .with_middleware(|middleware, _| {
            // the SPA's API, like Sanctum's stateful API: the session cookie and CSRF, and JSON for every answer
            middleware.api(|api| {
                api.append(EncryptCookies::default())
                    .append(StartSession)
                    .append(PreventRequestForgery::new());
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
