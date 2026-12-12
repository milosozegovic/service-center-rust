use laravel::auth::policy;

use crate::enums::core::Permission;
use crate::models::User;
use crate::models::crm::Asset;

pub struct AssetPolicy;

#[policy]
impl AssetPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::AssetsView).await
    }

    pub async fn view(user: &User, _asset: &Asset) -> laravel::Result<bool> {
        user.has_permission(Permission::AssetsView).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::AssetsCreate).await
    }

    pub async fn update(user: &User, _asset: &Asset) -> laravel::Result<bool> {
        user.has_permission(Permission::AssetsUpdate).await
    }

    pub async fn delete(user: &User, _asset: &Asset) -> laravel::Result<bool> {
        user.has_permission(Permission::AssetsDelete).await
    }
}
