use laravel::auth::policy;

use crate::enums::core::Permission;
use crate::models::User;

/// The PHP version's `manage-settings` gate: the settings screens, and models without a policy of their own.
pub struct SettingsPolicy;

#[policy]
impl SettingsPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::SettingsManage).await
    }
}
