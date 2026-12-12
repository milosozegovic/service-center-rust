use laravel::auth::policy;

use crate::enums::core::Permission;
use crate::models::User;
use crate::models::inventory::Supplier;

pub struct SupplierPolicy;

#[policy]
impl SupplierPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryView).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryUpdate).await
    }

    pub async fn update(user: &User, _supplier: &Supplier) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryUpdate).await
    }
}
