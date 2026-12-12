use laravel::Enum;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Named `<area>.<action>`. Which role has which is in `Role::permissions()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum, ToSchema)]
pub enum Permission {
    #[serde(rename = "clients.view")]
    ClientsView,
    #[serde(rename = "clients.create")]
    ClientsCreate,
    #[serde(rename = "clients.update")]
    ClientsUpdate,
    #[serde(rename = "clients.delete")]
    ClientsDelete,
    #[serde(rename = "assets.view")]
    AssetsView,
    #[serde(rename = "assets.create")]
    AssetsCreate,
    #[serde(rename = "assets.update")]
    AssetsUpdate,
    #[serde(rename = "assets.delete")]
    AssetsDelete,
    #[serde(rename = "work_orders.view")]
    WorkOrdersView,
    #[serde(rename = "work_orders.create")]
    WorkOrdersCreate,
    #[serde(rename = "work_orders.update")]
    WorkOrdersUpdate,
    /// Items, stock, receipts and suppliers.
    #[serde(rename = "inventory.view")]
    InventoryView,
    /// Items, suppliers and stock in.
    #[serde(rename = "inventory.update")]
    InventoryUpdate,
    /// Stock corrections.
    #[serde(rename = "inventory.adjust")]
    InventoryAdjust,
    /// The business, locations, numbering, statuses, tool types and fields.
    #[serde(rename = "settings.manage")]
    SettingsManage,
    #[serde(rename = "users.manage")]
    UsersManage,
}

impl Permission {
    /// In the PHP enum's order, which is the order the sync creates them in, and so their ids.
    pub const ALL: [Self; 16] = [
        Self::ClientsView,
        Self::ClientsCreate,
        Self::ClientsUpdate,
        Self::ClientsDelete,
        Self::AssetsView,
        Self::AssetsCreate,
        Self::AssetsUpdate,
        Self::AssetsDelete,
        Self::WorkOrdersView,
        Self::WorkOrdersCreate,
        Self::WorkOrdersUpdate,
        Self::InventoryView,
        Self::InventoryUpdate,
        Self::InventoryAdjust,
        Self::SettingsManage,
        Self::UsersManage,
    ];
}
