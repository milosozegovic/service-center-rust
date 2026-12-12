use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::spa;
use crate::http::handlers::work::intake_slips;

pub fn routes(route: &mut Router) {
    route.get("/login", spa::login);

    // documents open in their own tab, with the session; someone signed out is sent to sign in (PHP log 021)
    route.middleware(Authenticate).group(|route| {
        route.get("/documents/work-orders/{work_order}/intake-slip", intake_slips::show);
    });

    route.fallback(spa::fallback);
}
