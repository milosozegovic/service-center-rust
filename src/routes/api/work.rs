use laravel::prelude::*;

use crate::http::handlers::work::{assignees, status_changes, summary, work_order_statuses, work_orders};

pub fn routes(route: &mut Router) {
    route.get("/work-order-statuses", work_order_statuses::index);

    route.get("/work-orders/assignees", assignees::index);
    route.get("/work-orders/summary", summary::show);
    route.get("/work-orders", work_orders::index);
    route.post("/work-orders", work_orders::store);
    route.get("/work-orders/{work_order}", work_orders::show);
    route.put("/work-orders/{work_order}", work_orders::update);
    route.post("/work-orders/{work_order}/status", status_changes::store);
}
