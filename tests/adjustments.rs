mod common;

use app::actions::inventory::{Delivery, Line, receive_stock};
use app::enums::core::Role;
use app::models::User;
use app::models::core::Location;
use app::models::inventory::{Item, StockLevel, Unit};
use app::testing::assign_role;
use common::assert_described;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn manager() -> laravel::Result<User> {
    let user = User::factory().create().await?;
    assign_role(&user, Role::Manager).await?;

    Ok(user)
}

async fn main_location() -> laravel::Result<Location> {
    Location::query()
        .filter(Location::archived_at.is_null())
        .order_by(Location::position)
        .order_by(Location::id)
        .first_or_fail()
        .await
}

/// An item with 5 in stock at the first location, as the PHP test's `beforeEach` had it.
async fn item() -> laravel::Result<Item> {
    let unit = Unit::query()
        .order_by(Unit::position)
        .order_by(Unit::id)
        .first_or_fail()
        .await?;
    let item = create!(Item {
        name: "Лежај 608ZZ",
        unit_id: unit.id,
        part_number: "608ZZ",
    })
    .await?;
    receive_stock(
        Delivery {
            location_id: main_location().await?.id,
            supplier_id: None,
            document_number: None,
            notes: None,
        },
        vec![Line {
            item_id: item.id,
            quantity: "5".parse()?,
            unit_cost: None,
        }],
        None,
    )
    .await?;

    Ok(item)
}

async fn stock_of(item: &Item) -> laravel::Result<String> {
    let level = StockLevel::query()
        .filter(StockLevel::item_id.eq(item.id) & StockLevel::location_id.eq(main_location().await?.id))
        .first_or_fail()
        .await?;

    Ok(level.quantity.with_scale(3).to_string())
}

async fn adjust(app: &Application, user: &User, item: &Item, data: Value) -> laravel::Result<TestResponse> {
    let mut body = json!({ "location_id": main_location().await?.id });
    body.as_object_mut()
        .expect("an object")
        .extend(data.as_object().cloned().unwrap_or_default());

    Ok(app
        .post(format!("/api/items/{}/adjustments", item.id))
        .acting_as(user)
        .json(body)
        .await)
}

#[laravel::test]
async fn sets_stock_to_what_was_counted_recording_the_difference(app: Application) -> laravel::Result<()> {
    let user = manager().await?;
    let item = item().await?;

    let response = adjust(&app, &user, &item, json!({ "reason": "count", "quantity": 3 })).await?;

    response
        .assert_created()
        .assert_json_path("data.quantity", "-2.000")
        .assert_json_path("data.balance_after", "3.000")
        .assert_json_path("data.type", "adjustment")
        .assert_json_path("data.reason", "count")
        .assert_json_path("data.user", user.name.as_str());
    assert_described(&response, "items.adjustments");

    Ok(())
}

#[laravel::test]
async fn takes_damaged_or_lost_goods_out_of_stock(app: Application) -> laravel::Result<()> {
    let user = manager().await?;

    for reason in ["damage", "loss"] {
        let item = item().await?;

        adjust(&app, &user, &item, json!({ "reason": reason, "quantity": 2 }))
            .await?
            .assert_created();

        assert_eq!(stock_of(&item).await?, "3.000", "{reason}");
    }

    Ok(())
}

#[laravel::test]
async fn takes_a_change_with_a_note_for_other_reasons(app: Application) -> laravel::Result<()> {
    let user = manager().await?;
    let item = item().await?;

    adjust(&app, &user, &item, json!({ "reason": "other", "quantity": -1 }))
        .await?
        .assert_unprocessable()
        .assert_invalid(&["note"]);
    adjust(
        &app,
        &user,
        &item,
        json!({ "reason": "other", "quantity": -1, "note": "Пао на под" }),
    )
    .await?
    .assert_created()
    .assert_json_path("data.note", "Пао на под");

    assert_eq!(stock_of(&item).await?, "4.000");

    Ok(())
}

#[laravel::test]
async fn refuses_a_correction_that_changes_nothing(app: Application) -> laravel::Result<()> {
    let user = manager().await?;
    let item = item().await?;

    adjust(&app, &user, &item, json!({ "reason": "count", "quantity": 5 }))
        .await?
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Стање се овом корекцијом не мијења.",
            "errors": { "quantity": ["Стање се овом корекцијом не мијења."] },
        }));
    adjust(
        &app,
        &user,
        &item,
        json!({ "reason": "other", "quantity": 0, "note": "ништа" }),
    )
    .await?
    .assert_invalid(&["quantity"]);
    adjust(&app, &user, &item, json!({ "reason": "damage", "quantity": 0 }))
        .await?
        .assert_invalid(&["quantity"]);

    assert_eq!(stock_of(&item).await?, "5.000");

    Ok(())
}

#[laravel::test]
async fn lets_damage_take_stock_below_zero(app: Application) -> laravel::Result<()> {
    let user = manager().await?;
    let item = item().await?;

    adjust(&app, &user, &item, json!({ "reason": "damage", "quantity": 7 }))
        .await?
        .assert_created();

    assert_eq!(stock_of(&item).await?, "-2.000");

    Ok(())
}

#[laravel::test]
async fn corrects_stock_left_at_an_archived_location(app: Application) -> laravel::Result<()> {
    let user = manager().await?;
    let item = item().await?;
    let closed = create!(Location {
        name: "Стара филијала",
        position: 2,
        archived_at: laravel::now()
    })
    .await?;

    adjust(
        &app,
        &user,
        &item,
        json!({ "location_id": closed.id, "reason": "count", "quantity": 1.5 }),
    )
    .await?
    .assert_created()
    .assert_json_path("data.quantity", "1.500")
    .assert_json_path("data.location.name", "Стара филијала");

    Ok(())
}

/// The bodies the PHP version's validator gave, from `StockAdjustmentRequest`'s rules, which depend on the reason
/// (ideas/018).
#[laravel::test]
async fn words_the_correction_errors_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = manager().await?;
    let item = item().await?;
    let post = |data: Value| {
        app.post(format!("/api/items/{}/adjustments", item.id))
            .acting_as(&user)
            .json(data)
    };
    let location = "Поље локација је обавезно.";

    post(json!({})).await.assert_unprocessable().assert_exact_json(json!({
        "message": "Поље локација је обавезно. (и још 2 грешака)",
        "errors": {
            "location_id": [location],
            "reason": ["Поље разлог је обавезно."],
            "quantity": ["Поље количина је обавезно."],
        },
    }));
    post(json!({ "location_id": 999999, "reason": "other", "quantity": 0 }))
        .await
        .assert_exact_json(json!({
            "message": "Одабрано поље локација није валидно. (и још 2 грешака)",
            "errors": {
                "location_id": ["Одабрано поље локација није валидно."],
                "quantity": ["Одабрани елемент поља количина није валидан."],
                "note": ["Поље напомена је обавезно."],
            },
        }));
    post(json!({ "location_id": 999999, "reason": "other", "quantity": -1000001, "note": "n".repeat(1001) }))
        .await
        .assert_exact_json(json!({
            "message": "Одабрано поље локација није валидно. (и још 2 грешака)",
            "errors": {
                "location_id": ["Одабрано поље локација није валидно."],
                "quantity": ["Поље количина мора бити најмање -1000000."],
                "note": ["Поље напомена мора садржати мање од 1000 карактера."],
            },
        }));

    for (data, quantity) in [
        (
            json!({ "reason": "damage", "quantity": 0 }),
            json!(["Поље количина мора да буде већи од 0."]),
        ),
        (
            json!({ "reason": "loss", "quantity": -1 }),
            json!([
                "Поље количина мора бити најмање 0.",
                "Поље количина мора да буде већи од 0."
            ]),
        ),
        (
            json!({ "reason": "count", "quantity": 1.2345 }),
            json!(["Количина мора имати 0-3 децималних места."]),
        ),
        (
            json!({ "reason": "count", "quantity": 1000001 }),
            json!(["Поље количина мора бити мање од 1000000."]),
        ),
        (
            json!({ "reason": "count", "quantity": -1 }),
            json!(["Поље количина мора бити најмање 0."]),
        ),
    ] {
        let count = quantity.as_array().map_or(0, Vec::len);
        post(data.clone()).await.assert_exact_json(json!({
            "message": format!("{location} (и још {count} грешака)"),
            "errors": { "location_id": [location], "quantity": quantity },
        }));
    }

    post(json!({ "reason": "x", "quantity": "abc" }))
        .await
        .assert_exact_json(json!({
            "message": "Поље локација је обавезно. (и још 3 грешака)",
            "errors": {
                "location_id": [location],
                "reason": ["Вредност поља разлог није у листи дозвољених вредности."],
                "quantity": ["Поље количина мора бити број.", "Количина мора имати 0-3 децималних места."],
            },
        }));

    Ok(())
}
