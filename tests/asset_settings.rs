mod common;

use app::enums::core::{CustomFieldEntity, Role};
use app::models::User;
use app::models::core::CustomField;
use app::models::crm::{Asset, AssetType};
use app::testing::assign_role;
use common::assert_described;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn owner() -> laravel::Result<User> {
    let user = User::factory().create().await?;
    assign_role(&user, Role::Owner).await?;

    Ok(user)
}

async fn asset_fields() -> laravel::Result<Vec<CustomField>> {
    CustomField::query()
        .filter(CustomField::entity.eq(CustomFieldEntity::Asset))
        .order_by(CustomField::position)
        .order_by(CustomField::id)
        .get()
        .await
}

fn names(response: &TestResponse, key: &str) -> Vec<String> {
    response.json()["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item[key].as_str().map(str::to_owned))
        .collect()
}

#[laravel::test]
async fn adds_a_type_last_refusing_a_name_taken_in_either_script(app: Application) -> laravel::Result<()> {
    let user = owner().await?;

    let added = app
        .post("/api/asset-types")
        .acting_as(&user)
        .json(json!({ "name": "Компресор" }))
        .await;
    added.assert_created().assert_json_path("data.archived", false);
    assert_described(&added, "asset-types.store");

    let types = app.get("/api/asset-types").acting_as(&user).await;
    assert_eq!(names(&types, "name").last().map(String::as_str), Some("Компресор"));
    assert_described(&types, "asset-types.index");

    app.post("/api/asset-types")
        .acting_as(&user)
        .json(json!({ "name": "busilica" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље назив већ постоји.",
            "errors": { "name": ["Поље назив већ постоји."] },
        }));

    Ok(())
}

#[laravel::test]
async fn a_renamed_type_is_searchable_on_its_tools_right_away(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let asset_type = AssetType::query()
        .order_by(AssetType::id)
        .first()
        .await?
        .expect("a type");
    let asset = create!(Asset::factory() { asset_type_id: asset_type.id }).await?;

    app.travel(1.hours());
    let renamed = app
        .put(format!("/api/asset-types/{}", asset_type.id))
        .acting_as(&user)
        .json(json!({ "name": "Ротациони чекић" }))
        .await;
    renamed.assert_ok().assert_json_path("data.name", "Ротациони чекић");
    assert_described(&renamed, "asset-types.update");

    app.get("/api/assets?search=rotacioni")
        .acting_as(&user)
        .await
        .assert_json_path("data.0.id", asset.id);
    assert_eq!(Asset::find_or_fail(asset.id).await?.updated_at, asset.updated_at);

    Ok(())
}

#[laravel::test]
async fn archiving_again_keeps_the_first_date(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let asset_type = AssetType::query()
        .order_by(AssetType::id)
        .first()
        .await?
        .expect("a type");
    let url = format!("/api/asset-types/{}", asset_type.id);
    let archive = |archived: bool| {
        app.put(&url)
            .acting_as(&user)
            .json(json!({ "name": asset_type.name.clone(), "archived": archived }))
    };

    archive(true).await.assert_json_path("data.archived", true);
    let first = AssetType::find_or_fail(asset_type.id).await?.archived_at;

    app.travel(1.days());
    archive(true).await.assert_ok();
    assert_eq!(AssetType::find_or_fail(asset_type.id).await?.archived_at, first);

    archive(false).await.assert_json_path("data.archived", false);

    Ok(())
}

#[laravel::test]
async fn puts_types_in_a_new_order(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let mut ids: Vec<u64> = AssetType::query().order_by(AssetType::id).pluck(AssetType::id).await?;
    ids.reverse();

    let ordered = app
        .put("/api/asset-types/order")
        .acting_as(&user)
        .json(json!({ "ids": ids }))
        .await;
    ordered.assert_ok();
    assert_described(&ordered, "asset-types.order");
    let order: Vec<u64> = ordered.json()["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["id"].as_u64())
        .collect();
    assert_eq!(order, ids);

    app.put("/api/asset-types/order")
        .acting_as(&user)
        .json(json!({ "ids": [ids[0], ids[0], 999999] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["ids.0", "ids.1", "ids.2"]);

    Ok(())
}

#[laravel::test]
async fn adds_a_field_with_a_key_from_its_label(app: Application) -> laravel::Result<()> {
    let user = owner().await?;

    let added = app
        .post("/api/asset-fields")
        .acting_as(&user)
        .json(json!({ "label": "Пречник листа (mm)", "type": "number", "searchable": true }))
        .await;

    added
        .assert_created()
        .assert_json_path("data.key", "precnik_lista_mm")
        .assert_json_path("data.type", "number")
        .assert_json_path("data.options", Value::Null)
        .assert_json_path("data.required", false)
        .assert_json_path("data.searchable", true);
    assert_described(&added, "asset-fields.store");
    assert_eq!(
        asset_fields().await?.last().map(|field| field.key.clone()).as_deref(),
        Some("precnik_lista_mm")
    );

    Ok(())
}

/// The PHP version's bodies, word for word.
#[laravel::test]
async fn checks_a_field_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let cases = [
        (
            json!({ "label": "NAPAJANJE", "type": "select", "options": ["Prva", "prva", null], "asset_type_id": 999999 }),
            json!({
                "message": "Поље назив већ постоји. (и још 4 грешака)",
                "errors": {
                    "label": ["Поље назив већ постоји."],
                    "asset_type_id": ["Одабрано поље врста алата није валидно."],
                    "options.0": ["Поље опција има дуплирану вредност."],
                    "options.1": ["Поље опција има дуплирану вредност."],
                    "options.2": ["Поље опција је обавезно."],
                },
            }),
        ),
        (
            json!({ "label": "Боја", "type": "select", "options": [] }),
            json!({ "message": "Поље опције је обавезно.", "errors": { "options": ["Поље опције је обавезно."] } }),
        ),
        (
            json!({ "label": "Боја", "type": "color" }),
            json!({
                "message": "Вредност поља врста поља није у листи дозвољених вредности.",
                "errors": { "type": ["Вредност поља врста поља није у листи дозвољених вредности."] },
            }),
        ),
    ];

    for (input, answer) in cases {
        app.post("/api/asset-fields")
            .acting_as(&user)
            .json(input)
            .await
            .assert_unprocessable()
            .assert_exact_json(answer);
    }

    Ok(())
}

#[laravel::test]
async fn a_field_keeps_its_key_and_type(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let source = asset_fields()
        .await?
        .into_iter()
        .find(|field| field.key == "power_source")
        .expect("a field");

    let updated = app
        .put(format!("/api/asset-fields/{}", source.id))
        .acting_as(&user)
        .json(json!({ "label": "Извор напајања", "type": "text", "options": [" Мрежно ", "Акумулаторско"] }))
        .await;

    updated
        .assert_ok()
        .assert_json_path("data.key", "power_source")
        .assert_json_path("data.label", "Извор напајања")
        .assert_json_path("data.type", "select")
        .assert_json_path("data.options", json!(["Мрежно", "Акумулаторско"]));
    assert_described(&updated, "asset-fields.update");

    Ok(())
}

#[laravel::test]
async fn a_field_made_searchable_finds_its_tools_right_away(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let watts = asset_fields()
        .await?
        .into_iter()
        .find(|field| field.key == "power_watts")
        .expect("a field");
    let mut values = serde_json::Map::new();
    values.insert("power_watts".into(), json!(2350));
    let asset_type = AssetType::query()
        .order_by(AssetType::id)
        .first()
        .await?
        .expect("a type");
    let asset = create!(Asset::factory() {
        asset_type_id: asset_type.id,
        custom_fields: app::models::crm::CustomFields(values),
    })
    .await?;
    let search = || app.get("/api/assets?search=2350").acting_as(&user);
    search().await.assert_json_count_at("data", 0);

    app.put(format!("/api/asset-fields/{}", watts.id))
        .acting_as(&user)
        .json(json!({ "label": watts.label, "searchable": true }))
        .await
        .assert_ok();
    search().await.assert_json_path("data.0.id", asset.id);

    app.put(format!("/api/asset-fields/{}", watts.id))
        .acting_as(&user)
        .json(json!({ "label": watts.label, "searchable": true, "archived": true }))
        .await
        .assert_ok();
    search().await.assert_json_count_at("data", 0);

    Ok(())
}

#[laravel::test]
async fn lists_and_orders_fields_with_or_without_archived_ones(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let fields = asset_fields().await?;
    let mut ids: Vec<u64> = fields.iter().map(|field| field.id).collect();
    ids.reverse();
    app.put(format!("/api/asset-fields/{}", fields[0].id))
        .acting_as(&user)
        .json(json!({ "label": fields[0].label, "options": fields[0].options, "archived": true }))
        .await
        .assert_ok();

    let ordered = app
        .put("/api/asset-fields/order")
        .acting_as(&user)
        .json(json!({ "ids": ids }))
        .await;
    ordered.assert_ok();
    assert_described(&ordered, "asset-fields.order");
    assert_eq!(names(&ordered, "key").len(), fields.len());

    let active = app.get("/api/asset-fields").acting_as(&user).await;
    assert_described(&active, "asset-fields.index");
    assert_eq!(names(&active, "key").len(), fields.len() - 1);
    assert_eq!(names(&active, "key").first(), names(&ordered, "key").first());

    let everything = app.get("/api/asset-fields?archived=1").acting_as(&user).await;
    assert_eq!(names(&everything, "key"), names(&ordered, "key"));

    Ok(())
}
