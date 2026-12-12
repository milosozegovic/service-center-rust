use laravel::auth::policy;

use crate::enums::core::Permission;
use crate::models::User;
use crate::models::crm::Client;

pub struct ClientPolicy;

#[policy]
impl ClientPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::ClientsView).await
    }

    pub async fn view(user: &User, _client: &Client) -> laravel::Result<bool> {
        user.has_permission(Permission::ClientsView).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::ClientsCreate).await
    }

    pub async fn update(user: &User, _client: &Client) -> laravel::Result<bool> {
        user.has_permission(Permission::ClientsUpdate).await
    }

    pub async fn delete(user: &User, _client: &Client) -> laravel::Result<bool> {
        user.has_permission(Permission::ClientsDelete).await
    }
}
