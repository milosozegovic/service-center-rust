mod common;

use app::actions::work::{Intake, create_work_order};
use app::enums::core::Role;
use app::enums::work::WorkStage;
use app::models::User;
use app::models::core::{Location, Setting};
use app::models::crm::Asset;
use app::models::inventory::{Item, Unit};
use app::models::work::{WorkOrder, WorkOrderStatus};
use app::support::money;
use app::testing::assign_role;
use common::assert_described;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn owner() -> laravel::Result<User> {
    let user = User::factory().create().await?;
    assign_role(&user, Role::Owner).await?;

    Ok(user)
}

/// The PHP tests' `workOrder()`.
async fn work_order() -> laravel::Result<WorkOrder> {
    let asset = Asset::factory().from_template().await?.create().await?;

    create_work_order(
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
    .await
}

async fn main_location() -> laravel::Result<Location> {
    Ok(Location::query()
        .filter(Location::archived_at.is_null())
        .order_by(Location::position)
        .order_by(Location::id)
        .first()
        .await?
        .expect("the installation's location"))
}

fn ids(response: &TestResponse) -> Vec<u64> {
    response.json()["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| row["id"].as_u64())
        .collect()
}

async fn vat_payer(rate: i64) -> laravel::Result<()> {
    let mut business = Setting::read("business").await?;
    business.insert("vat_payer".to_owned(), Value::from(true));
    business.insert("vat_rate".to_owned(), Value::from(rate));

    Setting::write("business", Value::Object(business)).await
}

/// An item priced as typed on the item form, with or without VAT.
async fn item(price: &str, includes_vat: bool) -> laravel::Result<Item> {
    let unit = Unit::query()
        .order_by(Unit::position)
        .first()
        .await?
        .expect("the installation's units");
    let (net, gross) = money::amounts(&price.parse::<Decimal>()?, includes_vat, &money::vat_rate().await?);

    create!(Item {
        name: "Прекидач 230 V",
        unit_id: unit.id,
        part_number: "PN-1",
        search_text: "prekidac 230 v",
        price_net: net,
        price_gross: gross,
        price_includes_vat: includes_vat,
    })
    .await
}

async fn prices(item: &Item) -> laravel::Result<(String, String)> {
    let item = Item::find_or_fail(item.id).await?;
    let text = |amount: Option<Decimal>| amount.map(|amount| amount.to_string()).unwrap_or_default();

    Ok((text(item.price_net), text(item.price_gross)))
}

async fn business(app: &Application, user: &User, changes: Value) -> TestResponse {
    let mut data = json!({ "name": "Сервис алата", "vat_payer": true, "vat_rate": 17 });
    if let (Some(data), Some(changes)) = (data.as_object_mut(), changes.as_object()) {
        data.extend(changes.clone());
    }

    app.put("/api/settings/business").acting_as(user).json(data).await
}

#[laravel::test]
async fn recalculates_the_amount_that_wasnt_typed_when_the_vat_rate_changes(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = owner().await?;

    for (change, net, gross) in [
        (json!({ "vat_rate": 17.5 }), "10.00", "11.75"),
        (json!({ "vat_payer": false }), "10.00", "10.00"),
    ] {
        business(&app, &user, json!({})).await.assert_ok();
        let item = item("10.00", false).await?;
        assert_eq!(prices(&item).await?, ("10.00".to_owned(), "11.70".to_owned()));

        let updated = business(&app, &user, change).await;
        updated.assert_ok();
        assert_described(&updated, "settings.business.update");

        assert_eq!(prices(&item).await?, (net.to_owned(), gross.to_owned()));
    }

    Ok(())
}

#[laravel::test]
async fn keeps_a_price_typed_with_vat_and_recalculates_the_one_without(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = owner().await?;
    let item = item("1.00", true).await?;

    business(&app, &user, json!({ "vat_payer": false })).await.assert_ok();
    assert_eq!(prices(&item).await?, ("1.00".to_owned(), "1.00".to_owned()));

    business(&app, &user, json!({ "vat_payer": true, "vat_rate": 17 }))
        .await
        .assert_ok();
    assert_eq!(prices(&item).await?, ("0.85".to_owned(), "1.00".to_owned()));

    Ok(())
}

#[laravel::test]
async fn leaves_prices_alone_when_the_rate_stays(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = owner().await?;
    let item = item("1.00", true).await?;
    app.travel(1.minutes());

    business(&app, &user, json!({ "name": "Ново име" }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Ново име");

    assert_eq!(Item::find_or_fail(item.id).await?.updated_at, item.updated_at);
    assert_eq!(Setting::read("business").await?["name"], "Ново име");

    Ok(())
}

#[laravel::test]
async fn shows_the_business_and_keeps_what_was_typed(app: Application) -> laravel::Result<()> {
    let user = owner().await?;

    let shown = app.get("/api/settings/business").acting_as(&user).await;
    shown.assert_ok().assert_json_path("data.vat_payer", false);
    assert_described(&shown, "settings.business.show");

    business(
        &app,
        &user,
        json!({
            "legal_name": "Сервис алата Петровић с.п.",
            "city": "Бањалука",
            "email": "servis@example.com",
            "tax_number": "4400000000001",
            "vat_number": "400000000001",
            "vat_rate": "17.5",
        }),
    )
    .await
    .assert_ok();

    app.get("/api/settings/business")
        .acting_as(&user)
        .await
        .assert_json_path("data.legal_name", "Сервис алата Петровић с.п.")
        .assert_json_path("data.tax_number", "4400000000001")
        .assert_json_path("data.vat_payer", true)
        .assert_json_path("data.vat_rate", 17.5)
        .assert_json_path("data.phone", Value::Null);

    Ok(())
}

#[laravel::test]
async fn words_the_business_errors_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let put = |data: Value| app.put("/api/settings/business").acting_as(&user).json(data);

    put(json!({})).await.assert_unprocessable().assert_exact_json(json!({
        "message": "Поље назив је обавезно. (и још 2 грешака)",
        "errors": {
            "name": ["Поље назив је обавезно."],
            "vat_payer": ["Поље обвезник ПДВ-а је обавезно."],
            "vat_rate": ["Поље стопа ПДВ-а је обавезно."],
        },
    }));
    put(json!({
        "name": "n".repeat(101),
        "email": "x",
        "tax_number": "12",
        "vat_number": "abc",
        "vat_payer": true,
        "vat_rate": 100.555,
        "postal_code": "1".repeat(21),
    }))
    .await
    .assert_unprocessable()
    .assert_exact_json(json!({
        "message": "Поље назив мора садржати мање од 100 карактера. (и још 6 грешака)",
        "errors": {
            "name": ["Поље назив мора садржати мање од 100 карактера."],
            "postal_code": ["Поље поштански број мора садржати мање од 20 карактера."],
            "email": ["Формат поља е-пошта није валидан."],
            "tax_number": ["Поље ЈИБ мора садржати 13 цифара."],
            "vat_number": ["Поље ПДВ број мора садржати 12 цифара."],
            "vat_rate": ["Поље стопа ПДВ-а мора бити мање од 100.", "Стопа ПДВ-а мора имати 0-2 децималних места."],
        },
    }));
    put(json!({ "name": "Сервис", "vat_payer": true, "vat_rate": "abc" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље стопа ПДВ-а мора бити број. (и још 1 грешака)",
            "errors": {
                "vat_rate": ["Поље стопа ПДВ-а мора бити број.", "Стопа ПДВ-а мора имати 0-2 децималних места."],
            },
        }));
    put(json!({ "name": "Сервис", "vat_payer": true, "vat_rate": -1 }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље стопа ПДВ-а мора бити најмање 0.",
            "errors": { "vat_rate": ["Поље стопа ПДВ-а мора бити најмање 0."] },
        }));

    Ok(())
}

#[laravel::test]
async fn adds_a_location_refusing_a_name_thats_already_taken_in_either_script(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let post = |name: String| {
        app.post("/api/locations")
            .acting_as(&user)
            .json(json!({ "name": name }))
    };

    let added = post("Филијала Центар".to_owned()).await;
    added.assert_created().assert_json_path("data.archived", false);
    assert_described(&added, "locations.store");

    for taken in ["Filijala centar".to_owned(), main_location().await?.name] {
        post(taken).await.assert_unprocessable().assert_exact_json(json!({
            "message": "Поље назив већ постоји.",
            "errors": { "name": ["Поље назив већ постоји."] },
        }));
    }

    app.post("/api/locations")
        .acting_as(&user)
        .json(json!({ "name": main_location().await?.name, "phone": "1".repeat(51) }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље назив већ постоји. (и још 1 грешака)",
            "errors": {
                "name": ["Поље назив већ постоји."],
                "phone": ["Поље телефон мора садржати мање од 50 карактера."],
            },
        }));

    Ok(())
}

/// As PHP's `fill`: an edit that leaves a field out keeps its value, and one that sends it empty clears it.
#[laravel::test]
async fn keeps_what_a_location_edit_leaves_out(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let added = app
        .post("/api/locations")
        .acting_as(&user)
        .json(json!({ "name": "Филијала", "address": "Краља Петра 1", "phone": "051/111-222" }))
        .await;
    let url = format!("/api/locations/{}", added.json()["data"]["id"]);

    app.put(&url)
        .acting_as(&user)
        .json(json!({ "name": "Филијала Центар", "phone": null }))
        .await
        .assert_ok()
        .assert_json_path("data.address", "Краља Петра 1")
        .assert_json_path("data.phone", Value::Null);

    Ok(())
}

#[laravel::test]
async fn keeps_at_least_one_active_location(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let main = main_location().await?;
    let archive = || {
        app.put(format!("/api/locations/{}", main.id))
            .acting_as(&user)
            .json(json!({ "name": main.name, "archived": true }))
    };

    archive().await.assert_unprocessable().assert_exact_json(json!({
        "message": "Мора остати бар једна активна локација.",
        "errors": { "archived": ["Мора остати бар једна активна локација."] },
    }));

    let branch = create!(Location {
        name: "Друга локација",
        position: 1
    })
    .await?;

    let archived = archive().await;
    archived.assert_ok().assert_json_path("data.archived", true);
    assert_described(&archived, "locations.update");
    assert_eq!(work_order().await?.location_id, branch.id);

    Ok(())
}

#[laravel::test]
async fn puts_the_locations_in_a_new_order(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let main = main_location().await?;
    let branch = create!(Location {
        name: "Друга локација",
        position: 1
    })
    .await?;

    let ordered = app
        .put("/api/locations/order")
        .acting_as(&user)
        .json(json!({ "ids": [branch.id, main.id] }))
        .await;
    ordered.assert_ok();
    assert_described(&ordered, "locations.order");
    assert_eq!(ids(&ordered)[..2], [branch.id, main.id]);
    assert_eq!(work_order().await?.location_id, branch.id);

    let listed = app.get("/api/locations").acting_as(&user).await;
    assert_eq!(ids(&listed)[..2], [branch.id, main.id]);

    app.put("/api/locations/order")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље ids је обавезно.",
            "errors": { "ids": ["Поље ids је обавезно."] },
        }));
    app.put("/api/locations/order")
        .acting_as(&user)
        .json(json!({ "ids": [999_999, 999_999] }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље ids.0 има дуплирану вредност. (и још 1 грешака)",
            "errors": {
                "ids.0": ["Поље ids.0 има дуплирану вредност."],
                "ids.1": ["Поље ids.1 има дуплирану вредност."],
            },
        }));

    Ok(())
}

#[laravel::test]
async fn keeps_a_received_status_for_intake(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let received = WorkOrderStatus::query()
        .filter(WorkOrderStatus::stage.eq(WorkStage::Received))
        .first()
        .await?
        .expect("the installation's received status");
    let update = |changes: Value| {
        let mut data = json!({ "name": received.name, "stage": "received", "color": received.color });
        if let (Some(data), Some(changes)) = (data.as_object_mut(), changes.as_object()) {
            data.extend(changes.clone());
        }

        app.put(format!("/api/work-order-statuses/{}", received.id))
            .acting_as(&user)
            .json(data)
    };
    let last_received =
        "Мора остати бар један активан статус у фази „Примљено“: нови налози добијају први такав статус.";

    update(json!({ "archived": true }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({ "message": last_received, "errors": { "archived": [last_received] } }));
    update(json!({ "stage": "in_progress" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({ "message": last_received, "errors": { "stage": [last_received] } }));

    let added = app
        .post("/api/work-order-statuses")
        .acting_as(&user)
        .json(json!({ "name": "Пријем у филијали", "stage": "received", "color": "sky" }))
        .await;
    added.assert_created().assert_json_path("data.color", "sky");
    assert_described(&added, "work-order-statuses.store");

    let archived = update(json!({ "archived": true })).await;
    archived.assert_ok().assert_json_path("data.archived", true);
    assert_described(&archived, "work-order-statuses.update");

    let order = work_order().await?;
    let status = WorkOrderStatus::find_or_fail(order.status_id).await?;
    assert_eq!(status.name, "Пријем у филијали");

    Ok(())
}

#[laravel::test]
async fn puts_the_statuses_in_a_new_order_and_words_the_errors_as_the_php_version_did(
    app: Application,
) -> laravel::Result<()> {
    let user = owner().await?;
    let statuses = app.get("/api/work-order-statuses").acting_as(&user).await;
    let mut order = ids(&statuses);
    order.reverse();

    let ordered = app
        .put("/api/work-order-statuses/order")
        .acting_as(&user)
        .json(json!({ "ids": order }))
        .await;
    ordered.assert_ok();
    assert_described(&ordered, "work-order-statuses.order");
    assert_eq!(ids(&ordered), order);

    app.post("/api/work-order-statuses")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље назив је обавезно. (и још 2 грешака)",
            "errors": {
                "name": ["Поље назив је обавезно."],
                "stage": ["Поље фаза је обавезно."],
                "color": ["Поље боја је обавезно."],
            },
        }));
    let first = WorkOrderStatus::find_or_fail(order[order.len() - 1]).await?;
    app.post("/api/work-order-statuses")
        .acting_as(&user)
        .json(json!({ "name": first.name, "stage": "x", "color": "pink" }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље назив већ постоји. (и још 2 грешака)",
            "errors": {
                "name": ["Поље назив већ постоји."],
                "stage": ["Вредност поља фаза није у листи дозвољених вредности."],
                "color": ["Вредност поља боја није у листи дозвољених вредности."],
            },
        }));

    Ok(())
}

#[laravel::test]
async fn lets_the_owner_change_the_numbering(app: Application) -> laravel::Result<()> {
    let user = owner().await?;

    let changed = app
        .put("/api/settings/work-order-numbering")
        .acting_as(&user)
        .json(json!({ "prefix": "RN-", "yearly": false, "next": 500 }))
        .await;
    changed.assert_ok().assert_exact_json(json!({
        "data": { "prefix": "RN-", "yearly": false, "next": 500, "preview": "RN-500" },
    }));
    assert_described(&changed, "settings.work-order-numbering.update");

    let shown = app.get("/api/settings/work-order-numbering").acting_as(&user).await;
    shown.assert_json_path("data.preview", "RN-500");
    assert_described(&shown, "settings.work-order-numbering.show");

    assert_eq!(work_order().await?.number, "RN-500");

    Ok(())
}

#[laravel::test]
async fn refuses_a_prefix_with_spaces_or_symbols_and_a_next_number_below_1(app: Application) -> laravel::Result<()> {
    let user = owner().await?;
    let put = |data: Value| {
        app.put("/api/settings/work-order-numbering")
            .acting_as(&user)
            .json(data)
    };

    put(json!({ "prefix": "RN 1#", "yearly": false, "next": 0 }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Формат поља префикс није валидан. (и још 1 грешака)",
            "errors": {
                "prefix": ["Формат поља префикс није валидан."],
                "next": ["Поље сљедећи број мора бити најмање 1."],
            },
        }));
    put(json!({})).await.assert_unprocessable().assert_exact_json(json!({
        "message": "Поље број по години је обавезно. (и још 1 грешака)",
        "errors": {
            "yearly": ["Поље број по години је обавезно."],
            "next": ["Поље сљедећи број је обавезно."],
        },
    }));
    put(json!({ "prefix": "RN-RN-RN-RN", "yearly": true, "next": 10_000_000 }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље префикс мора садржати мање од 10 карактера. (и још 1 грешака)",
            "errors": {
                "prefix": ["Поље префикс мора садржати мање од 10 карактера."],
                "next": ["Поље сљедећи број мора бити мање од 9999999."],
            },
        }));
    put(json!({ "yearly": true, "next": 1.5 }))
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље сљедећи број мора бити број.",
            "errors": { "next": ["Поље сљедећи број мора бити број."] },
        }));

    Ok(())
}
