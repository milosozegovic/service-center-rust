mod common;

use app::enums::core::{CustomFieldEntity, Language, Role};
use app::models::User;
use app::models::core::CustomField;
use app::models::crm::{Asset, AssetType, Client, CustomFields};
use app::testing::assign_role;
use common::assert_described;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Map, Value};

async fn signed_in(role: Role, language: Option<Language>) -> laravel::Result<User> {
    let user = create!(User::factory() { language: language }).await?;
    assign_role(&user, role).await?;

    Ok(user)
}

async fn first_type() -> laravel::Result<AssetType> {
    let types = AssetType::query()
        .order_by(AssetType::position)
        .order_by(AssetType::id)
        .get()
        .await?;

    Ok(types.into_iter().next().expect("the template's types"))
}

async fn field(key: &str) -> laravel::Result<CustomField> {
    let field = CustomField::query()
        .filter(CustomField::entity.eq(CustomFieldEntity::Asset) & CustomField::key.eq(key))
        .first()
        .await?;

    Ok(field.expect("the template's field"))
}

/// The PHP test's tool: Makita HP1631, SN-12345, of the first type.
async fn tool(client: &Client, custom_fields: Value) -> laravel::Result<Value> {
    Ok(json!({
        "client_id": client.id,
        "asset_type_id": first_type().await?.id,
        "brand": "Makita",
        "model": "HP1631",
        "identifier": "SN-12345",
        "custom_fields": custom_fields,
    }))
}

fn stored(asset: &Asset) -> Value {
    Value::Object(asset.custom_fields.0.clone())
}

fn id(response: &TestResponse) -> u64 {
    response.json()["data"]["id"].as_u64().expect("an id")
}

#[laravel::test]
async fn adds_a_tool_with_the_templates_fields_stored_by_type(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let client = create!(Client::factory() { name: "Марко Марковић" }).await?;
    let source = field("power_source").await?.options.expect("choices").0[0].clone();

    let response = app
        .post("/api/assets")
        .acting_as(&user)
        .json(
            tool(
                &client,
                json!({ "power_source": source, "power_watts": "710", "purchase_date": "2024-03-15" }),
            )
            .await?,
        )
        .await;

    response
        .assert_created()
        .assert_json_path("data.client", json!({ "id": client.id, "name": "Марко Марковић" }))
        .assert_json_path("data.type.id", first_type().await?.id)
        .assert_json_missing_path("data.owner_changes");
    assert_described(&response, "assets.store");
    assert_eq!(
        stored(&Asset::find_or_fail(id(&response)).await?),
        json!({ "power_source": source, "power_watts": 710, "purchase_date": "2024-03-15" })
    );

    Ok(())
}

/// The PHP version's bodies, word for word, except Latin's summary (ideas/013). Fields are named by their labels as
/// stored, in every language (ideas/015).
#[laravel::test]
async fn checks_each_custom_field_by_its_type(app: Application) -> laravel::Result<()> {
    let type_id = first_type().await?.id;
    let cases = [
        (
            Language::SerbianCyrillic,
            json!({
                "client_id": 999999,
                "asset_type_id": type_id,
                "brand": "b".repeat(101),
                "custom_fields": { "power_source": "Нуклеарни", "power_watts": "много", "purchase_date": "15.03.2024." },
            }),
            json!({
                "message": "Одабрано поље власник није валидно. (и још 4 грешака)",
                "errors": {
                    "client_id": ["Одабрано поље власник није валидно."],
                    "brand": ["Поље марка мора садржати мање од 100 карактера."],
                    "custom_fields.power_source": ["Одабрано поље Напајање није валидно."],
                    "custom_fields.power_watts": ["Поље Снага (W) мора бити број."],
                    "custom_fields.purchase_date": ["Поље Датум куповине не одговара формату Y-m-d."],
                },
            }),
        ),
        (
            Language::SerbianLatin,
            json!({}),
            json!({
                "message": "Polje vlasnik je obavezno. (i još 1 grešaka)",
                "errors": {
                    "client_id": ["Polje vlasnik je obavezno."],
                    "asset_type_id": ["Polje vrsta je obavezno."],
                },
            }),
        ),
        (
            Language::English,
            json!({
                "client_id": 999999,
                "asset_type_id": type_id,
                "custom_fields": { "power_source": "Nuclear", "power_watts": "lots", "purchase_date": "15.03.2024." },
            }),
            json!({
                "message": "The selected owner is invalid. (and 3 more errors)",
                "errors": {
                    "client_id": ["The selected owner is invalid."],
                    "custom_fields.power_source": ["The selected Напајање is invalid."],
                    "custom_fields.power_watts": ["The Снага (W) field must be a number."],
                    "custom_fields.purchase_date": ["The Датум куповине field must match the format Y-m-d."],
                },
            }),
        ),
    ];

    for (language, input, answer) in cases {
        let user = signed_in(Role::FrontDesk, Some(language)).await?;

        app.post("/api/assets")
            .acting_as(&user)
            .json(input)
            .await
            .assert_unprocessable()
            .assert_exact_json(answer);
    }

    Ok(())
}

#[laravel::test]
async fn requires_a_field_the_business_marked_required(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let client = Client::factory().create().await?;
    let mut watts = field("power_watts").await?;
    update!(watts { required: true }).await?;

    app.post("/api/assets")
        .acting_as(&user)
        .json(tool(&client, json!({})).await?)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("custom_fields.power_watts", "Поље Снага (W) је обавезно.")]);

    Ok(())
}

#[laravel::test]
async fn wont_add_a_tool_for_an_archived_client(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let mut client = Client::factory().create().await?;
    update!(client {
        deleted_at: laravel::now()
    })
    .await?;

    app.post("/api/assets")
        .acting_as(&user)
        .json(tool(&client, json!({})).await?)
        .await
        .assert_unprocessable()
        .assert_invalid(&["client_id"]);

    Ok(())
}

#[laravel::test]
async fn finds_tools_by_serial_number_model_owner_and_searchable_fields(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let client = create!(Client::factory() { name: "Марко Марковић" }).await?;
    app.post("/api/assets")
        .acting_as(&user)
        .json(tool(&client, json!({ "battery_platform": "LXT 18V" })).await?)
        .await
        .assert_created();
    let other = create!(Client::factory() { name: "Јелена Јовановић" }).await?;
    create!(Asset::factory() {
        client: &other,
        asset_type_id: first_type().await?.id,
        brand: "Bosch",
        model: "GBH 2-26",
        identifier: "X-1",
    })
    .await?;

    for search in [
        "SN-12345",
        "hp1631",
        "%D0%BC%D0%B0%D1%80%D0%BA%D0%BE%D0%B2%D0%B8%D1%9B",
        "lxt",
    ] {
        let response = app.get(format!("/api/assets?search={search}")).acting_as(&user).await;

        response
            .assert_ok()
            .assert_json_count_at("data", 1)
            .assert_json_path("data.0.identifier", "SN-12345");
        assert_described(&response, "assets.index");
    }

    Ok(())
}

#[laravel::test]
async fn records_each_change_of_owner_newest_first(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Јована" }).await?;
    assign_role(&user, Role::FrontDesk).await?;
    let [first, second, third] = [
        create!(Client::factory() { name: "Први" }).await?,
        create!(Client::factory() { name: "Други" }).await?,
        create!(Client::factory() { name: "Трећи" }).await?,
    ];
    let created = app
        .post("/api/assets")
        .acting_as(&user)
        .json(tool(&first, json!({})).await?)
        .await;
    let url = format!("/api/assets/{}", id(&created));

    for owner in [&second, &second, &third] {
        app.put(&url)
            .acting_as(&user)
            .json(tool(owner, json!({})).await?)
            .await
            .assert_ok();
    }

    let response = app.get(&url).acting_as(&user).await;
    response
        .assert_ok()
        .assert_json_path("data.client.name", "Трећи")
        .assert_json_count_at("data.owner_changes", 2)
        .assert_json_path("data.owner_changes.0.from", json!({ "id": second.id, "name": "Други" }))
        .assert_json_path("data.owner_changes.0.to", json!({ "id": third.id, "name": "Трећи" }))
        .assert_json_path("data.owner_changes.0.user", "Јована")
        .assert_json_path("data.owner_changes.1.from.name", "Први");
    assert_described(&response, "assets.show");

    Ok(())
}

#[laravel::test]
async fn keeps_values_of_other_fields_drops_unknown_keys_and_removes_cleared_ones(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let client = Client::factory().create().await?;
    let type_id = first_type().await?.id;
    let mut purchase = field("purchase_date").await?;
    update!(purchase {
        archived_at: laravel::now()
    })
    .await?;
    create!(CustomField {
        entity: CustomFieldEntity::Asset,
        asset_type_id: Some(type_id + 1),
        key: "blade_size",
        label: "Пречник листа",
        r#type: app::enums::core::CustomFieldType::Text,
    })
    .await?;
    let mut values = Map::new();
    values.insert("purchase_date".into(), json!("2020-01-01"));
    values.insert("blade_size".into(), json!("230 mm"));
    values.insert("power_watts".into(), json!(710));
    let asset = create!(Asset::factory() {
        client: &client,
        asset_type_id: type_id,
        custom_fields: CustomFields(values),
    })
    .await?;

    app.put(format!("/api/assets/{}", asset.id))
        .acting_as(&user)
        .json(
            tool(
                &client,
                json!({ "power_watts": "", "made_up": "x", "power_source": null }),
            )
            .await?,
        )
        .await
        .assert_ok()
        .assert_json_path(
            "data.custom_fields",
            json!({ "purchase_date": "2020-01-01", "blade_size": "230 mm" }),
        );

    Ok(())
}

#[laravel::test]
async fn a_select_keeps_a_choice_removed_since(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let client = Client::factory().create().await?;
    let mut values = Map::new();
    values.insert("power_source".into(), json!("Парно"));
    let asset = create!(Asset::factory() {
        client: &client,
        asset_type_id: first_type().await?.id,
        custom_fields: CustomFields(values),
    })
    .await?;

    app.put(format!("/api/assets/{}", asset.id))
        .acting_as(&user)
        .json(tool(&client, json!({ "power_source": "Парно" })).await?)
        .await
        .assert_ok();
    app.post("/api/assets")
        .acting_as(&user)
        .json(tool(&client, json!({ "power_source": "Парно" })).await?)
        .await
        .assert_invalid(&["custom_fields.power_source"]);

    Ok(())
}

#[laravel::test]
async fn an_archived_type_is_refused_for_a_new_tool_but_kept_by_one_that_has_it(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let client = Client::factory().create().await?;
    let mut archived = first_type().await?;
    let asset = create!(Asset::factory() { client: &client, asset_type_id: archived.id }).await?;
    update!(archived {
        archived_at: laravel::now()
    })
    .await?;

    app.post("/api/assets")
        .acting_as(&user)
        .json(tool(&client, json!({})).await?)
        .await
        .assert_invalid(&["asset_type_id"]);
    app.put(format!("/api/assets/{}", asset.id))
        .acting_as(&user)
        .json(tool(&client, json!({})).await?)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn lists_one_clients_tools_sorted_and_without_archived_ones(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Owner, Some(Language::SerbianLatin)).await?;
    let [ana, cedo] = [
        create!(Client::factory() { name: "Ana" }).await?,
        create!(Client::factory() { name: "Čedo" }).await?,
    ];
    let type_id = first_type().await?.id;
    let mut tools = Vec::new();
    for (client, model) in [(&ana, "A1"), (&cedo, "Z1"), (&ana, "A2")] {
        tools.push(create!(Asset::factory() { client: client, asset_type_id: type_id, model: model }).await?);
    }
    app.delete(format!("/api/assets/{}", tools[2].id))
        .acting_as(&user)
        .await
        .assert_no_content();

    let models = |response: &TestResponse| -> Vec<String> {
        response.json()["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|asset| asset["model"].as_str().map(str::to_owned))
            .collect()
    };

    let one_client = app
        .get(format!("/api/assets?client_id={}", ana.id))
        .acting_as(&user)
        .await;
    assert_eq!(models(&one_client), ["A1"]);

    let by_owner = app.get("/api/assets?sort=-client").acting_as(&user).await;
    assert_eq!(models(&by_owner), ["Z1", "A1"]);

    let newest_first = app.get("/api/assets").acting_as(&user).await;
    assert_eq!(models(&newest_first), ["Z1", "A1"]);

    app.get(format!("/api/assets/{}", tools[2].id))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
