use laravel::auth::policy;

use crate::enums::core::Permission;
use crate::models::User;
use crate::models::inventory::Receipt;

pub struct ReceiptPolicy;

#[policy]
impl ReceiptPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryView).await
    }

    pub async fn view(user: &User, _receipt: &Receipt) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryView).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryUpdate).await
    }
}
