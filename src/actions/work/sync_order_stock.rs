use laravel::model::update;
use laravel::numeric::Decimal;

use crate::actions::inventory::{Movement, ensure_stock_level, record_stock_movement};
use crate::enums::inventory::MovementType;
use crate::enums::work::{LineKind, WorkStage};
use crate::models::work::{WorkOrder, WorkOrderLine, WorkOrderStatus};

/// Keeps a work order's parts in step with stock (PHP log 019): out of stock once the work is done, back in stock
/// otherwise. Each line's `consumed_quantity` says what's out now, so only the difference is recorded. Call it inside
/// the caller's transaction.
pub async fn sync_order_stock(order: &WorkOrder, user_id: Option<u64>) -> laravel::Result<()> {
    let lines = WorkOrderLine::query()
        .filter(WorkOrderLine::order_id.eq(order.id) & WorkOrderLine::kind.eq(LineKind::Part))
        .lock_for_update()
        .get()
        .await?;
    let stage = WorkOrderStatus::find_or_fail(order.status_id).await?.stage;

    for line in lines {
        sync_line(order, stage, line, user_id).await?;
    }

    Ok(())
}

async fn sync_line(
    order: &WorkOrder,
    stage: WorkStage,
    mut line: WorkOrderLine,
    user_id: Option<u64>,
) -> laravel::Result<()> {
    let Some(item_id) = line.item_id else {
        return Ok(());
    };
    let zero = Decimal::from(0);
    let target = if WorkStage::USED.contains(&stage) {
        line.quantity.clone()
    } else {
        zero.clone()
    };
    let mut consumed = line.consumed_quantity.clone();
    let movement = |location_id: u64, quantity: Decimal| Movement {
        item_id,
        location_id,
        r#type: MovementType::Consumption,
        quantity,
        order_id: Some(order.id),
        user_id,
    };

    // parts taken at another location, before the work order moved, go back there
    if let Some(location_id) = line
        .consumed_location_id
        .filter(|&location| consumed > zero && location != order.location_id)
    {
        record_stock_movement(movement(location_id, consumed.clone())).await?;
        consumed = zero.clone();
    }

    let change = &target - &consumed;
    if change != zero {
        record_stock_movement(movement(order.location_id, -change)).await?;
    }
    ensure_stock_level(item_id, order.location_id).await?;

    let consumed_location_id = (target != zero).then_some(order.location_id);
    update!(line {
        consumed_quantity: target,
        consumed_location_id: consumed_location_id
    })
    .await?;

    Ok(())
}
