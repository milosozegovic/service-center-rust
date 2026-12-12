use laravel::prelude::*;

use crate::http::handlers::inventory::{item_movements, items, receipts, stock_adjustments, suppliers, units};

pub fn routes(route: &mut Router) {
    route.get("/units", units::index);
    route.get("/item-categories", units::categories);

    route.get("/suppliers", suppliers::index);
    route.post("/suppliers", suppliers::store);
    route.put("/suppliers/{supplier}", suppliers::update);

    route.get("/items/{item}/movements", item_movements::index);
    route.post("/items/{item}/adjustments", stock_adjustments::store);
    route.get("/items", items::index);
    route.post("/items", items::store);
    route.get("/items/{item}", items::show);
    route.put("/items/{item}", items::update);
    route.delete("/items/{item}", items::destroy);

    route.get("/receipts", receipts::index);
    route.post("/receipts", receipts::store);
    route.get("/receipts/{receipt}", receipts::show);
}
