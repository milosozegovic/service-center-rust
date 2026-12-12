use laravel::db;
use laravel::model::{create, update};

use super::sync_order_stock;
use crate::models::work::{WorkOrder, WorkOrderStatus, WorkOrderStatusChange};

/// Moves a work order to another status and records the change. Its parts leave stock when the work is done, and come
/// back when it's reopened or cancelled (PHP log 019). The same status again changes nothing.
pub async fn change_work_order_status(
    order: &mut WorkOrder,
    status: &WorkOrderStatus,
    user_id: Option<u64>,
) -> laravel::Result<()> {
    if order.status_id == status.id {
        return Ok(());
    }

    db::transaction(async |_| {
        create!(WorkOrderStatusChange {
            order_id: order.id,
            from_status_id: Some(order.status_id),
            to_status_id: status.id,
            user_id: user_id,
        })
        .await?;
        update!(order {
            status_id: status.id,
            status_changed_at: laravel::now()
        })
        .await?;

        sync_order_stock(order, user_id).await
    })
    .await
}
