use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::WorkOrderStatus;
use crate::models::User;

#[model(table = "work.order_status_changes")]
pub struct WorkOrderStatusChange {
    pub id: u64,
    pub order_id: u64,
    pub from_status_id: Option<u64>,
    pub to_status_id: u64,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "from_status_id")]
    pub from: BelongsTo<Option<WorkOrderStatus>>,
    #[belongs_to(foreign_key = "to_status_id")]
    pub to: BelongsTo<WorkOrderStatus>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}
