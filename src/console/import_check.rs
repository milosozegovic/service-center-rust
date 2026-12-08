use laravel::console::{Console, command};
use laravel::{db, hash};

use crate::models::User;
use crate::models::core::{CustomField, Location, Permission, Role, Setting};
use crate::models::crm::{Asset, AssetOwnerChange, AssetType, Client};
use crate::models::inventory::{Category, Item, Receipt, StockLevel, StockMovement, Supplier, Unit};
use crate::models::work::{WorkOrder, WorkOrderAccessory, WorkOrderLine, WorkOrderStatus, WorkOrderStatusChange};

/// Read every table through its model after importing the PHP version's data, and check an imported password.
#[command("import:check")]
pub async fn import_check(
    /// A username or email whose password to check; it's asked for.
    #[arg(long)]
    user: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let users = User::query().with(User::roles).get().await?;
    let roles = Role::query().with(Role::permissions).get().await?;
    let read = [
        ("public.users", users.len()),
        ("core.model_has_roles", users.iter().map(|user| user.roles.len()).sum()),
        ("core.roles", roles.len()),
        (
            "core.role_has_permissions",
            roles.iter().map(|role| role.permissions.len()).sum(),
        ),
        ("core.permissions", Permission::all().await?.len()),
        ("core.locations", Location::all().await?.len()),
        ("core.settings", Setting::all().await?.len()),
        ("core.custom_fields", CustomField::all().await?.len()),
        ("crm.clients", Client::all().await?.len()),
        ("crm.asset_types", AssetType::all().await?.len()),
        ("crm.assets", Asset::all().await?.len()),
        ("crm.asset_owner_changes", AssetOwnerChange::all().await?.len()),
        ("inventory.units", Unit::all().await?.len()),
        ("inventory.categories", Category::all().await?.len()),
        ("inventory.suppliers", Supplier::all().await?.len()),
        ("inventory.items", Item::all().await?.len()),
        ("inventory.receipts", Receipt::all().await?.len()),
        ("inventory.stock_levels", StockLevel::all().await?.len()),
        ("inventory.stock_movements", StockMovement::all().await?.len()),
        ("work.statuses", WorkOrderStatus::all().await?.len()),
        ("work.orders", WorkOrder::all().await?.len()),
        ("work.order_accessories", WorkOrderAccessory::all().await?.len()),
        ("work.order_lines", WorkOrderLine::all().await?.len()),
        ("work.order_status_changes", WorkOrderStatusChange::all().await?.len()),
    ];

    let mut unread = 0;
    for (table, read) in read {
        let rows = db::table(table).count().await?;
        if u64::try_from(read) == Ok(rows) {
            console.line(format!("{table}: {rows}"));
        } else {
            console.error(format!("{table}: read {read} of {rows} rows"));
            unread += 1;
        }
    }
    if unread > 0 {
        return Err(laravel::Error::msg(format!("{unread} tables weren't read whole")));
    }
    console.success("Every model reads its rows.");

    if let Some(login) = user {
        let login = login.to_lowercase();
        let signs_in_as = |user: &&User| {
            [&user.username, &user.email]
                .into_iter()
                .any(|name| name.as_deref() == Some(&login))
        };
        let Some(user) = users.iter().find(signs_in_as) else {
            return Err(laravel::Error::msg(format!("No user {login}.")));
        };
        let password = console.password(format!("{login}'s password")).await?;

        if !hash::check(&password, &user.password).await {
            return Err(laravel::Error::msg(format!("The password doesn't match {login}'s.")));
        }
        console.success(format!("{login}'s password signs in."));
    }

    Ok(())
}
