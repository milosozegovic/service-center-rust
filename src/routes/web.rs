use laravel::prelude::*;

use crate::http::handlers::spa;

pub fn routes(route: &mut Router) {
    route.get("/login", spa::login);

    route.fallback(spa::fallback);
}
