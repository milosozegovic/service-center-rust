use app::enums::crm::ClientType;
use app::models::User;
use app::models::crm::{Asset, AssetType, Client};
use app::models::inventory::{Item, StockLevel};
use app::models::work::WorkOrder;
use app::seeders;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_users_email_and_username_are_stored_lowercase(_app: Application) -> laravel::Result<()> {
    let mut user = create!(User::factory() { email: "Ana.Petrovic@Example.COM", username: "AnaP" }).await?;

    assert_eq!(user.email.as_deref(), Some("ana.petrovic@example.com"));
    assert_eq!(user.username.as_deref(), Some("anap"));

    update!(user { username: "ANA" }).await?;

    assert_eq!(User::find_or_fail(user.id).await?.username.as_deref(), Some("ana"));

    Ok(())
}

#[laravel::test]
async fn a_clients_search_text_follows_its_columns(_app: Application) -> laravel::Result<()> {
    let mut client = create!(Client::factory() {
        name: "Ђорђе Петровић",
        phone: "065/123-456",
        email: None::<String>,
        city: "Бања Лука",
    })
    .await?;

    assert_eq!(client.search_text, "dorde petrovic 065123456 banja luka");

    update!(client { city: "Bijeljina" }).await?;

    assert_eq!(
        Client::find_or_fail(client.id).await?.search_text,
        "dorde petrovic 065123456 bijeljina"
    );

    Ok(())
}

#[laravel::test]
async fn a_person_has_no_tax_numbers(_app: Application) -> laravel::Result<()> {
    let person = create!(Client::factory() { tax_number: "4123456789012", vat_number: "123456789012" }).await?;
    let company = Client::factory().company().create().await?;

    assert_eq!((person.tax_number, person.vat_number), (None, None));
    assert_eq!(company.r#type, ClientType::Company);
    assert!(
        company
            .tax_number
            .is_some_and(|number| number.len() == 13 && number.starts_with('4'))
    );

    Ok(())
}

#[laravel::test]
async fn tools_from_the_catalog_get_the_templates_types_and_fields(_app: Application) -> laravel::Result<()> {
    let assets = Asset::factory().from_template().await?.count(20).create().await?;
    let types = AssetType::query().pluck(AssetType::id).await?;

    for asset in &assets {
        assert!(types.contains(&asset.asset_type_id));
        assert!(asset.brand.is_some() && asset.model.is_some());

        let battery = asset.custom_fields.get("battery_platform");
        let power_source = asset.custom_fields.get("power_source").and_then(|value| value.as_str());
        assert_eq!(
            battery.is_some(),
            power_source == Some("Акумулаторско"),
            "{:?}",
            asset.custom_fields
        );

        // the battery platform is the template's searchable field
        if let Some(platform) = battery.and_then(|value| value.as_str()) {
            assert!(
                asset.search_text.contains(&platform.to_lowercase()),
                "{}",
                asset.search_text
            );
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_demo_adds_clients_tools_work_orders_and_parts_once(app: Application) -> laravel::Result<()> {
    seeders::demo().await?;

    app.assert_database_count("crm.clients", 62).await;
    app.assert_database_has(
        "crm.clients",
        json!({ "name": "Ђорђе Петровић", "city": "Бања Лука", "phone": "065/123-456" }),
    )
    .await;
    let assets = Asset::query().count().await?;
    assert!((40..=120).contains(&assets), "{assets} tools");

    app.assert_database_count("work.orders", 30).await;
    let numbers: Vec<String> = WorkOrder::query()
        .order_by(WorkOrder::created_at)
        .pluck(WorkOrder::number)
        .await?;
    assert_eq!(numbers, (1..=30).map(|number| number.to_string()).collect::<Vec<_>>());

    app.assert_database_count("inventory.items", 20).await;
    app.assert_database_count("inventory.suppliers", 3).await;
    app.assert_database_count("inventory.receipts", 4).await;
    let rotor = Item::query().filter(Item::sku.eq("1004")).first_or_fail().await?;
    assert_eq!(rotor.name, "Ротор GA9020");
    assert_eq!(
        rotor.search_text,
        "rotor ga9020 makita rotori i statori 5167362 1004 5167362 1004"
    );
    assert_eq!(
        rotor.price_gross.map(|price| price.to_string()),
        Some("89.00".to_owned())
    );
    let stocked = StockLevel::query().count().await?;
    assert!((4..=20).contains(&stocked), "{stocked} items in stock");

    seeders::demo().await?;

    app.assert_database_count("crm.clients", 62).await;
    assert_eq!(Asset::query().count().await?, assets);
    app.assert_database_count("work.orders", 30).await;
    app.assert_database_count("inventory.items", 20).await;
    app.assert_database_count("inventory.receipts", 4).await;

    Ok(())
}
