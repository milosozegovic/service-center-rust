use laravel::db;
use laravel::model::update;
use laravel::numeric::Decimal;

use crate::enums::work::LineKind;
use crate::models::work::WorkOrderLine;

/// After goods are received: ordered parts of that item on open work orders at that location are marked arrived,
/// oldest order first, as far as the received quantity covers each line (PHP log 019).
pub async fn mark_arrived_parts(item_id: u64, location_id: u64, mut quantity: Decimal) -> laravel::Result<()> {
    let lines = WorkOrderLine::query()
        .filter(
            WorkOrderLine::kind.eq(LineKind::Part)
                & WorkOrderLine::item_id.eq(item_id)
                & WorkOrderLine::ordered_at.is_not_null()
                & WorkOrderLine::arrived_at.is_null()
                & WorkOrderLine::on_open_order()
                & db::raw!(
                    "exists (select 1 from work.orders where work.orders.id = work.order_lines.order_id \
                     and work.orders.location_id = {location_id})"
                ),
        )
        .order_by(WorkOrderLine::ordered_at)
        .order_by(WorkOrderLine::id)
        .get()
        .await?;

    for mut line in lines {
        if quantity < line.quantity {
            break;
        }

        quantity = &quantity - &line.quantity;
        update!(line {
            arrived_at: laravel::now()
        })
        .await?;
    }

    Ok(())
}
