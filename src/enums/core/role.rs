use laravel::Enum;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::Permission;

/// The fixed roles. What each allows comes from the permissions it's given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Manager,
    FrontDesk,
    Technician,
    Accountant,
}

impl Role {
    pub const ALL: [Self; 5] = [
        Self::Owner,
        Self::Manager,
        Self::FrontDesk,
        Self::Technician,
        Self::Accountant,
    ];

    /// Changing a list needs a migration that runs `sync_role_permissions`, so installations pick it up on update.
    pub fn permissions(self) -> Vec<Permission> {
        use Permission::*;

        match self {
            Self::Owner => Permission::ALL.to_vec(),
            Self::Manager => Permission::ALL
                .into_iter()
                .filter(|permission| !matches!(permission, SettingsManage | UsersManage))
                .collect(),
            Self::FrontDesk => vec![
                ClientsView,
                ClientsCreate,
                ClientsUpdate,
                AssetsView,
                AssetsCreate,
                AssetsUpdate,
                WorkOrdersView,
                WorkOrdersCreate,
                WorkOrdersUpdate,
                InventoryView,
                InventoryUpdate,
            ],
            // technicians have the tool in their hands, so they may correct its details
            Self::Technician => vec![
                ClientsView,
                AssetsView,
                AssetsUpdate,
                WorkOrdersView,
                WorkOrdersUpdate,
                InventoryView,
            ],
            Self::Accountant => vec![ClientsView, AssetsView, WorkOrdersView, InventoryView],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The PHP version's table (App\Enums\Core\Role::permissions() at dd0b4df), so nothing is lost in the port.
    #[test]
    fn each_role_has_the_php_versions_permissions() {
        let table: [(Role, &[&str]); 5] = [
            (
                Role::Owner,
                &[
                    "clients.view",
                    "clients.create",
                    "clients.update",
                    "clients.delete",
                    "assets.view",
                    "assets.create",
                    "assets.update",
                    "assets.delete",
                    "work_orders.view",
                    "work_orders.create",
                    "work_orders.update",
                    "inventory.view",
                    "inventory.update",
                    "inventory.adjust",
                    "settings.manage",
                    "users.manage",
                ],
            ),
            (
                Role::Manager,
                &[
                    "clients.view",
                    "clients.create",
                    "clients.update",
                    "clients.delete",
                    "assets.view",
                    "assets.create",
                    "assets.update",
                    "assets.delete",
                    "work_orders.view",
                    "work_orders.create",
                    "work_orders.update",
                    "inventory.view",
                    "inventory.update",
                    "inventory.adjust",
                ],
            ),
            (
                Role::FrontDesk,
                &[
                    "clients.view",
                    "clients.create",
                    "clients.update",
                    "assets.view",
                    "assets.create",
                    "assets.update",
                    "work_orders.view",
                    "work_orders.create",
                    "work_orders.update",
                    "inventory.view",
                    "inventory.update",
                ],
            ),
            (
                Role::Technician,
                &[
                    "clients.view",
                    "assets.view",
                    "assets.update",
                    "work_orders.view",
                    "work_orders.update",
                    "inventory.view",
                ],
            ),
            (
                Role::Accountant,
                &["clients.view", "assets.view", "work_orders.view", "inventory.view"],
            ),
        ];

        for (role, expected) in table {
            let names: Vec<String> = role
                .permissions()
                .into_iter()
                .map(|permission| serde_json::to_value(permission).unwrap().as_str().unwrap().to_owned())
                .collect();

            assert_eq!(names, expected, "{role:?}");
        }
    }

    #[test]
    fn the_roles_keep_the_php_names() {
        let names: Vec<_> = Role::ALL.map(|role| serde_json::to_value(role).unwrap()).to_vec();

        assert_eq!(names, ["owner", "manager", "front_desk", "technician", "accountant"]);
    }
}
