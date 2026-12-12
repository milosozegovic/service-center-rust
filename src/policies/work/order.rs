use laravel::auth::policy;

use crate::enums::core::Permission;
use crate::models::User;
use crate::models::work::WorkOrder;

pub struct WorkOrderPolicy;

#[policy]
impl WorkOrderPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::WorkOrdersView).await
    }

    pub async fn view(user: &User, _order: &WorkOrder) -> laravel::Result<bool> {
        user.has_permission(Permission::WorkOrdersView).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::WorkOrdersCreate).await
    }

    pub async fn update(user: &User, _order: &WorkOrder) -> laravel::Result<bool> {
        user.has_permission(Permission::WorkOrdersUpdate).await
    }
}
