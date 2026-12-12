use laravel::prelude::*;

use crate::http::handlers::crm::clients;

pub fn routes(route: &mut Router) {
    route.get("/clients", clients::index);
    route.post("/clients", clients::store);
    route.get("/clients/{client}", clients::show);
    route.put("/clients/{client}", clients::update);
    route.delete("/clients/{client}", clients::destroy);
}
