use laravel::db;
use laravel::model::create;

use crate::enums::core::{Permission, Role};
use crate::models::core::{Permission as PermissionModel, Role as RoleModel};

/// Spatie's guard, which every role and permission row names.
const GUARD: &str = "web";

/// Creates the fixed roles and every permission, and gives each role exactly the permissions `Role::permissions()`
/// lists. What exists is found rather than created again, as spatie's `findOrCreate` did, so running it again changes
/// nothing and the ids stay in the enums' order.
pub async fn sync_role_permissions() -> laravel::Result<()> {
    db::transaction(async |_| {
        let existing = PermissionModel::query()
            .filter(PermissionModel::guard_name.eq(GUARD))
            .pluck(PermissionModel::name)
            .await?;
        for permission in Permission::ALL {
            if !existing.contains(&permission) {
                create!(PermissionModel {
                    name: permission,
                    guard_name: GUARD
                })
                .await?;
            }
        }
        let permissions = PermissionModel::query()
            .filter(PermissionModel::guard_name.eq(GUARD))
            .get()
            .await?;

        for role in Role::ALL {
            let model = RoleModel::first_or_create(
                RoleModel::name.eq(role) & RoleModel::guard_name.eq(GUARD),
                create!(RoleModel { .. }),
            )
            .await?;
            let wanted = role.permissions();
            let ids: Vec<u64> = permissions
                .iter()
                .filter(|permission| wanted.contains(&permission.name))
                .map(|permission| permission.id)
                .collect();

            model.permissions().sync(ids).await?;
        }

        Ok(())
    })
    .await
}
