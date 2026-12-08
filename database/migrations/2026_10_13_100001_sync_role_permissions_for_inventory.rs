use laravel::db::AnyTransaction;

use crate::actions::core::sync_role_permissions;

pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    sync_role_permissions().await
}
