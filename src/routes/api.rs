use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::NoContent;
use laravel::prelude::*;

use crate::http::handlers::core::{current_user, sessions, user_languages, user_passwords};

mod core;
mod crm;
mod inventory;
mod work;

pub fn routes(route: &mut Router) {
    // a fresh XSRF-TOKEN cookie, which the API group's middleware sets on every response
    route.get("/csrf-cookie", async || NoContent);

    route
        .post("/login", sessions::store)
        .middleware(RedirectIfAuthenticated);

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/user", current_user::show);
        route.put("/user/password", user_passwords::update);
        route.put("/user/language", user_languages::update);

        core::routes(route);
        crm::routes(route);
        inventory::routes(route);
        work::routes(route);
    });

    route.fallback(async || laravel::abort(404));
}
