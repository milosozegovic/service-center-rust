use laravel::http::NoContent;
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    // a fresh XSRF-TOKEN cookie, which the API group's middleware sets on every response
    route.get("/csrf-cookie", async || NoContent);

    route.fallback(async || laravel::abort(404));
}
