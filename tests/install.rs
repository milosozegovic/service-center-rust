use app::enums::core::{Permission, Role};
use app::enums::work::{StatusColor, WorkStage};
use app::models::User;
use app::models::core::{CustomField, Location, Role as RoleModel};
use app::models::crm::AssetType;
use app::models::inventory::Unit;
use app::models::work::WorkOrderStatus;
use app::seeders;
use laravel::db;
use laravel::hash;
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_installation_gets_the_roles_the_owner_a_location_units_and_the_template(
    app: Application,
) -> laravel::Result<()> {
    let users = User::query().with(User::roles).get().await?;
    let [owner] = users.as_slice() else {
        panic!("one user, not {}", users.len())
    };

    assert_eq!(owner.username.as_deref(), Some("admin"));
    assert_eq!(owner.email, None);
    assert!(hash::check("password", &owner.password).await);
    assert_eq!(
        owner.roles.iter().map(|role| role.name).collect::<Vec<_>>(),
        [Role::Owner]
    );

    let roles = RoleModel::query()
        .order_by(RoleModel::id)
        .pluck(RoleModel::name)
        .await?;
    assert_eq!(roles, Role::ALL);
    app.assert_database_count("core.permissions", 16).await;

    let locations = Location::query().pluck(Location::name).await?;
    assert_eq!(locations, ["Главна локација"]);

    let units = Unit::query().order_by(Unit::position).pluck(Unit::name).await?;
    assert_eq!(units, ["ком", "м", "л", "мл", "кг", "г"]);

    app.assert_database_count("crm.asset_types", 11).await;
    app.assert_database_count("core.custom_fields", 5).await;
    let statuses = WorkOrderStatus::query()
        .order_by(WorkOrderStatus::position)
        .get()
        .await?;
    assert_eq!(statuses.len(), 9);
    assert_eq!(
        (statuses[0].name.as_str(), statuses[0].stage, statuses[0].color),
        ("Примљено", WorkStage::Received, StatusColor::Sky)
    );
    assert_eq!(statuses[8].stage, WorkStage::Cancelled);

    app.assert_database_has("core.settings", json!({ "key": "work_orders.numbering" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn each_role_holds_exactly_its_permissions(_app: Application) -> laravel::Result<()> {
    let roles = RoleModel::query().with(RoleModel::permissions).get().await?;

    for role in roles {
        let mut held: Vec<Permission> = role.permissions.iter().map(|permission| permission.name).collect();
        held.sort_by_key(|permission| Permission::ALL.iter().position(|other| other == permission));

        assert_eq!(held, role.name.permissions(), "{:?}", role.name);
    }

    Ok(())
}

#[laravel::test]
async fn seeding_again_changes_nothing_and_keeps_the_first_account(app: Application) -> laravel::Result<()> {
    let mut owner = User::first_where(User::username.eq("admin"))
        .await?
        .expect("the seed's owner");
    update!(owner { name: "Власник" }).await?;
    // so the seeder demonstrably runs: it adds the location again
    db::table("core.locations").delete().await?;

    seeders::database().await?;

    let users = User::query().pluck(User::name).await?;
    assert_eq!(users, ["Власник"]);
    app.assert_database_count("core.locations", 1).await;
    app.assert_database_count("core.roles", 5).await;
    app.assert_database_count("core.permissions", 16).await;
    app.assert_database_count("core.role_has_permissions", 16 + 14 + 11 + 6 + 4)
        .await;
    app.assert_database_count("core.model_has_roles", 1).await;
    app.assert_database_count("inventory.units", 6).await;
    app.assert_database_count("crm.asset_types", 11).await;
    app.assert_database_count("core.custom_fields", 5).await;
    app.assert_database_count("work.statuses", 9).await;

    Ok(())
}

fn installation_in(locale: &'static str) -> Application {
    app::testing::without_seed().with_env("APP_LOCALE", locale).create()
}

fn latin() -> Application {
    installation_in("sr-Latn")
}

fn english() -> Application {
    installation_in("en")
}

async fn seed_lists() -> laravel::Result<Vec<String>> {
    seeders::location().await?;
    seeders::units().await?;
    seeders::industry_template().await?;

    let mut names = Location::query().pluck(Location::name).await?;
    names.extend(Unit::query().order_by(Unit::position).pluck(Unit::name).await?);
    names.extend(
        AssetType::query()
            .order_by(AssetType::position)
            .limit(2)
            .pluck(AssetType::name)
            .await?,
    );
    names.extend(
        CustomField::query()
            .order_by(CustomField::position)
            .limit(1)
            .pluck(CustomField::label)
            .await?,
    );
    names.extend(
        WorkOrderStatus::query()
            .order_by(WorkOrderStatus::position)
            .limit(4)
            .pluck(WorkOrderStatus::name)
            .await?,
    );

    Ok(names)
}

#[laravel::test(app = latin)]
async fn a_latin_installation_gets_the_lists_in_latin(_app: Application) -> laravel::Result<()> {
    let names = seed_lists().await?;

    assert_eq!(
        names,
        [
            "Glavna lokacija",
            "kom",
            "m",
            "l",
            "ml",
            "kg",
            "g",
            "Bušilica",
            "Bušilica-odvijač",
            "Napajanje",
            "Primljeno",
            "Dijagnostika",
            "U popravci",
            "Čeka odobrenje klijenta",
        ]
    );

    Ok(())
}

#[laravel::test(app = english)]
async fn an_english_installation_gets_the_lists_in_english(_app: Application) -> laravel::Result<()> {
    let names = seed_lists().await?;

    assert_eq!(
        names,
        [
            "Main location",
            "pcs",
            "m",
            "l",
            "ml",
            "kg",
            "g",
            "Drill",
            "Drill driver",
            "Power source",
            "Received",
            "Diagnosis",
            "Being repaired",
            "Waiting for client approval",
        ]
    );

    Ok(())
}
