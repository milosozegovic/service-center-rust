use laravel::prelude::*;

use crate::http::handlers::core::{business_profile, locations, users};

pub fn routes(route: &mut Router) {
    route.get("/settings/business", business_profile::show);
    route.put("/settings/business", business_profile::update);

    route.put("/locations/order", locations::order);
    route.get("/locations", locations::index);
    route.post("/locations", locations::store);
    route.put("/locations/{location}", locations::update);

    route.get("/users", users::index);
    route.post("/users", users::store);
    route.put("/users/{user}", users::update);
}
