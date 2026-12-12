use laravel::prelude::*;

use crate::http::handlers::work::{
    assignees, diagnostic_fees, lines, status_changes, summary, work_order_numbering, work_order_statuses, work_orders,
};

pub fn routes(route: &mut Router) {
    route.get("/settings/work-order-numbering", work_order_numbering::show);
    route.put("/settings/work-order-numbering", work_order_numbering::update);
    route.get("/settings/diagnostic-fee", diagnostic_fees::show);
    route.put("/settings/diagnostic-fee", diagnostic_fees::update);

    route.put("/work-order-statuses/order", work_order_statuses::order);
    route.get("/work-order-statuses", work_order_statuses::index);
    route.post("/work-order-statuses", work_order_statuses::store);
    route.put("/work-order-statuses/{work_order_status}", work_order_statuses::update);

    route.get("/work-orders/assignees", assignees::index);
    route.get("/work-orders/summary", summary::show);
    route.get("/work-orders", work_orders::index);
    route.post("/work-orders", work_orders::store);
    route.get("/work-orders/{work_order}", work_orders::show);
    route.put("/work-orders/{work_order}", work_orders::update);
    route.post("/work-orders/{work_order}/status", status_changes::store);
    route.put("/work-orders/{work_order}/diagnostic-fee", diagnostic_fees::choose);
    route.post("/work-orders/{work_order}/lines", lines::store);
    route.put("/work-orders/{work_order}/lines/{work_order_line}", lines::update);
    route.delete("/work-orders/{work_order}/lines/{work_order_line}", lines::destroy);
}
