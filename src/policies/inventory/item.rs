use laravel::auth::policy;

use crate::enums::core::Permission;
use crate::models::User;
use crate::models::inventory::Item;

pub struct ItemPolicy;

#[policy]
impl ItemPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryView).await
    }

    pub async fn view(user: &User, _item: &Item) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryView).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryUpdate).await
    }

    pub async fn update(user: &User, _item: &Item) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryUpdate).await
    }

    pub async fn delete(user: &User, _item: &Item) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryUpdate).await
    }

    pub async fn adjust(user: &User, _item: &Item) -> laravel::Result<bool> {
        user.has_permission(Permission::InventoryAdjust).await
    }
}
