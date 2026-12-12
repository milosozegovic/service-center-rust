use laravel::prelude::*;

use crate::http::handlers::crm::{asset_fields, asset_types, assets, clients};

pub fn routes(route: &mut Router) {
    route.get("/clients", clients::index);
    route.post("/clients", clients::store);
    route.get("/clients/{client}", clients::show);
    route.put("/clients/{client}", clients::update);
    route.delete("/clients/{client}", clients::destroy);

    route.put("/asset-types/order", asset_types::order);
    route.get("/asset-types", asset_types::index);
    route.post("/asset-types", asset_types::store);
    route.put("/asset-types/{asset_type}", asset_types::update);

    route.put("/asset-fields/order", asset_fields::order);
    route.get("/asset-fields", asset_fields::index);
    route.post("/asset-fields", asset_fields::store);
    route.put("/asset-fields/{asset_field}", asset_fields::update);

    route.get("/assets", assets::index);
    route.post("/assets", assets::store);
    route.get("/assets/{asset}", assets::show);
    route.put("/assets/{asset}", assets::update);
    route.delete("/assets/{asset}", assets::destroy);
}
