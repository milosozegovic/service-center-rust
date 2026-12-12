mod common;

use app::actions::work::{Intake, create_work_order};
use app::enums::core::{Permission, Role};
use app::enums::work::LineKind;
use app::models::User;
use app::models::crm::Asset;
use app::models::inventory::{Item, Unit};
use app::models::work::WorkOrderLine;
use app::testing::assign_role;
use common::assert_described;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

/// Each role against each area's endpoints, as the PHP version's `PermissionsTest`: a role gets 403 exactly when
/// `Role::permissions()` doesn't give it the endpoint's permission. A permitted request may still be refused by
/// validation, since the bodies are empty. Each phase adds its rows (ideas/009).
const ENDPOINTS: [(&str, &str, Permission, &str); 47] = [
    ("GET", "/api/clients", Permission::ClientsView, "clients.index"),
    ("GET", "/api/clients/{client}", Permission::ClientsView, "clients.show"),
    ("POST", "/api/clients", Permission::ClientsCreate, "clients.store"),
    (
        "PUT",
        "/api/clients/{client}",
        Permission::ClientsUpdate,
        "clients.update",
    ),
    (
        "DELETE",
        "/api/clients/{client}",
        Permission::ClientsDelete,
        "clients.destroy",
    ),
    ("GET", "/api/assets", Permission::AssetsView, "assets.index"),
    ("GET", "/api/asset-types", Permission::AssetsView, "asset-types.index"),
    ("POST", "/api/assets", Permission::AssetsCreate, "assets.store"),
    ("PUT", "/api/assets/{asset}", Permission::AssetsUpdate, "assets.update"),
    (
        "DELETE",
        "/api/assets/{asset}",
        Permission::AssetsDelete,
        "assets.destroy",
    ),
    (
        "GET",
        "/api/work-orders",
        Permission::WorkOrdersView,
        "work-orders.index",
    ),
    (
        "GET",
        "/api/work-orders/summary",
        Permission::WorkOrdersView,
        "work-orders.summary",
    ),
    (
        "GET",
        "/api/work-orders/{order}",
        Permission::WorkOrdersView,
        "work-orders.show",
    ),
    (
        "GET",
        "/api/work-order-statuses",
        Permission::WorkOrdersView,
        "work-order-statuses.index",
    ),
    (
        "POST",
        "/api/work-orders",
        Permission::WorkOrdersCreate,
        "work-orders.store",
    ),
    (
        "PUT",
        "/api/work-orders/{order}",
        Permission::WorkOrdersUpdate,
        "work-orders.update",
    ),
    (
        "POST",
        "/api/work-orders/{order}/status",
        Permission::WorkOrdersUpdate,
        "work-orders.status",
    ),
    (
        "GET",
        "/api/settings/business",
        Permission::SettingsManage,
        "settings.business.show",
    ),
    (
        "PUT",
        "/api/settings/business",
        Permission::SettingsManage,
        "settings.business.update",
    ),
    (
        "GET",
        "/api/settings/work-order-numbering",
        Permission::SettingsManage,
        "settings.work-order-numbering.show",
    ),
    (
        "PUT",
        "/api/settings/work-order-numbering",
        Permission::SettingsManage,
        "settings.work-order-numbering.update",
    ),
    ("POST", "/api/locations", Permission::SettingsManage, "locations.store"),
    (
        "POST",
        "/api/work-order-statuses",
        Permission::SettingsManage,
        "work-order-statuses.store",
    ),
    (
        "POST",
        "/api/asset-types",
        Permission::SettingsManage,
        "asset-types.store",
    ),
    (
        "POST",
        "/api/asset-fields",
        Permission::SettingsManage,
        "asset-fields.store",
    ),
    ("GET", "/api/users", Permission::UsersManage, "users.index"),
    ("POST", "/api/users", Permission::UsersManage, "users.store"),
    ("GET", "/api/items", Permission::InventoryView, "items.index"),
    ("GET", "/api/items/{item}", Permission::InventoryView, "items.show"),
    (
        "GET",
        "/api/items/{item}/movements",
        Permission::InventoryView,
        "items.movements",
    ),
    ("GET", "/api/receipts", Permission::InventoryView, "receipts.index"),
    ("GET", "/api/suppliers", Permission::InventoryView, "suppliers.index"),
    ("POST", "/api/items", Permission::InventoryUpdate, "items.store"),
    ("PUT", "/api/items/{item}", Permission::InventoryUpdate, "items.update"),
    (
        "DELETE",
        "/api/items/{item}",
        Permission::InventoryUpdate,
        "items.destroy",
    ),
    ("POST", "/api/receipts", Permission::InventoryUpdate, "receipts.store"),
    ("POST", "/api/suppliers", Permission::InventoryUpdate, "suppliers.store"),
    (
        "POST",
        "/api/items/{item}/adjustments",
        Permission::InventoryAdjust,
        "items.adjustments",
    ),
    (
        "POST",
        "/api/work-orders/{order}/lines",
        Permission::WorkOrdersUpdate,
        "work-orders.lines.store",
    ),
    (
        "PUT",
        "/api/work-orders/{order}/lines/{line}",
        Permission::WorkOrdersUpdate,
        "work-orders.lines.update",
    ),
    (
        "DELETE",
        "/api/work-orders/{order}/lines/{line}",
        Permission::WorkOrdersUpdate,
        "work-orders.lines.destroy",
    ),
    (
        "PUT",
        "/api/work-orders/{order}/diagnostic-fee",
        Permission::WorkOrdersUpdate,
        "work-orders.diagnostic-fee",
    ),
    (
        "GET",
        "/api/settings/diagnostic-fee",
        Permission::SettingsManage,
        "settings.diagnostic-fee.show",
    ),
    (
        "PUT",
        "/api/settings/diagnostic-fee",
        Permission::SettingsManage,
        "settings.diagnostic-fee.update",
    ),
    // a session route outside the API description (ideas/020)
    (
        "GET",
        "/documents/work-orders/{order}/intake-slip",
        Permission::WorkOrdersView,
        "",
    ),
    (
        "GET",
        "/api/settings/intake-slip",
        Permission::SettingsManage,
        "settings.intake-slip.show",
    ),
    (
        "PUT",
        "/api/settings/intake-slip",
        Permission::SettingsManage,
        "settings.intake-slip.update",
    ),
];

#[laravel::test]
async fn enforces_each_roles_permissions(app: Application) -> laravel::Result<()> {
    let unit = Unit::query().order_by(Unit::position).first_or_fail().await?;
    for role in Role::ALL {
        for (method, uri, permission, operation) in ENDPOINTS {
            let asset = Asset::factory().from_template().await?.create().await?;
            let user = create!(User::factory() {}).await?;
            assign_role(&user, role).await?;

            let order = create_work_order(
                Intake {
                    client_id: asset.client_id,
                    asset_id: asset.id,
                    location_id: None,
                    assigned_to: None,
                    fault_description: "Не ради".to_owned(),
                    visible_damage: None,
                    notes: None,
                    under_warranty: false,
                },
                Vec::new(),
                None,
            )
            .await?;
            let item = create!(Item {
                name: "Лежај 608ZZ",
                unit_id: unit.id,
                part_number: "608ZZ",
            })
            .await?;
            let line = create!(WorkOrderLine {
                order_id: order.id,
                kind: LineKind::Labor,
                description: "Чишћење",
                quantity: Decimal::from(1),
                unit_price_net: Decimal::from(10),
                unit_price_gross: Decimal::from(10),
                price_includes_vat: true,
                vat_rate: Decimal::from(0),
            })
            .await?;
            let uri = uri
                .replace("{line}", &line.id.to_string())
                .replace("{item}", &item.id.to_string())
                .replace("{client}", &asset.client_id.to_string())
                .replace("{asset}", &asset.id.to_string())
                .replace("{order}", &order.id.to_string());
            let request = match method {
                "GET" => app.get(&uri),
                "POST" => app.post(&uri),
                "PUT" => app.put(&uri),
                _ => app.delete(&uri),
            };
            let response = request.acting_as(&user).json(json!({})).await;

            let allowed = role.permissions().contains(&permission);
            assert_eq!(
                response.status().as_u16() == 403,
                !allowed,
                "{role:?} {method} {uri}: {}",
                response.status()
            );
            if response.status().is_success() && !operation.is_empty() {
                assert_described(&response, operation);
            }
        }
    }

    Ok(())
}

#[laravel::test]
async fn lets_anyone_signed_in_read_the_locations_and_units(app: Application) -> laravel::Result<()> {
    for role in Role::ALL {
        let user = create!(User::factory() {}).await?;
        assign_role(&user, role).await?;

        let locations = app.get("/api/locations").acting_as(&user).await;
        let units = app.get("/api/units").acting_as(&user).await;

        locations.assert_ok();
        assert_described(&locations, "locations.index");
        units.assert_ok();
        assert_described(&units, "units.index");
    }

    Ok(())
}
