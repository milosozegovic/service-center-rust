use laravel::db::seeder;

use crate::actions::core::sync_role_permissions;

/// The fixed roles and their permissions. Safe to run again.
#[seeder]
pub async fn roles() -> laravel::Result<()> {
    sync_role_permissions().await
}
