mod common;

use app::actions::work::{Intake, create_work_order};
use app::enums::core::{Language, Role};
use app::enums::work::LineKind;
use app::models::User;
use app::models::core::Setting;
use app::models::crm::Asset;
use app::models::inventory::{Item, Price, Unit};
use app::models::work::{WorkOrder, WorkOrderLine};
use app::support::money;
use app::testing::assign_role;
use common::assert_described;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn signed_in(role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    assign_role(&user, role).await?;

    Ok(user)
}

async fn business(changes: Value) -> laravel::Result<()> {
    let mut business = Setting::read("business").await?;
    business.extend(changes.as_object().cloned().unwrap_or_default());

    Setting::write("business", Value::Object(business)).await
}

async fn vat_payer(rate: i64) -> laravel::Result<()> {
    business(json!({ "vat_payer": true, "vat_rate": rate })).await
}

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

/// The PHP tests' `item()`: priced with VAT, as typed on the item form.
async fn item(name: &str, price: &str) -> laravel::Result<Item> {
    let unit = Unit::query()
        .order_by(Unit::position)
        .order_by(Unit::id)
        .first_or_fail()
        .await?;
    let price = Price::typed(Some(price.parse()?), true, &money::vat_rate().await?);

    create!(Item {
        name,
        unit_id: unit.id,
        part_number: format!("PN-{name}"),
        price_net: price.net,
        price_gross: price.gross,
        price_includes_vat: price.includes_vat,
    })
    .await
}

/// The PHP tests' `laborLine()`: saved as the line endpoint would, typed with VAT.
async fn labor_line(order: &WorkOrder) -> laravel::Result<WorkOrderLine> {
    let rate = money::vat_rate().await?;
    let (net, gross) = money::amounts(&"11.70".parse()?, true, &rate);

    create!(WorkOrderLine {
        order_id: order.id,
        kind: LineKind::Labor,
        description: "Чишћење и подмазивање",
        quantity: Decimal::from(1),
        unit_price_net: net,
        unit_price_gross: gross,
        price_includes_vat: true,
        vat_rate: rate,
        position: 1,
    })
    .await
}

fn lines_url(order: &WorkOrder) -> String {
    format!("/api/work-orders/{}/lines", order.id)
}

/// Through the API, as the PHP tests' `addPart()`: priced as the item is.
async fn add_part(app: &Application, user: &User, order: &WorkOrder, item: &Item, quantity: &str) -> TestResponse {
    let price = item
        .price_gross
        .as_ref()
        .map_or(0.0, |price| price.to_string().parse().unwrap_or(0.0));

    app.post(lines_url(order))
        .acting_as(user)
        .json(json!({
            "kind": "part",
            "item_id": item.id,
            "quantity": quantity,
            "price": price,
            "price_includes_vat": true,
        }))
        .await
}

fn labor(description: &str, quantity: f64, price: f64) -> Value {
    json!({
        "kind": "labor",
        "description": description,
        "quantity": quantity,
        "price": price,
        "price_includes_vat": false,
    })
}

#[laravel::test]
async fn prices_a_part_as_typed_with_vat_and_totals_it_from_that(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;
    let bearing = item("Лежај 6201-2RS", "6.50").await?;

    let response = add_part(&app, &user, &order, &bearing, "2").await;

    // 2 × 6,50 = 13,00 with VAT; 11,11 without, not 2 × 5,56 = 11,12
    response
        .assert_ok()
        .assert_json_path("data.lines.0.item.name", "Лежај 6201-2RS")
        .assert_json_path("data.lines.0.unit_price_net", "5.56")
        .assert_json_path("data.lines.0.unit_price_gross", "6.50")
        .assert_json_path("data.lines.0.total_net", "11.11")
        .assert_json_path("data.lines.0.total_gross", "13.00")
        .assert_json_path("data.lines.0.vat_rate", "17.00");
    assert_described(&response, "work-orders.lines.store");

    Ok(())
}

#[laravel::test]
async fn prices_labor_as_typed_without_vat_by_the_hour_or_flat(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;

    app.post(lines_url(&order))
        .acting_as(&user)
        .json(labor("Замјена лежаја", 1.5, 30.0))
        .await
        .assert_ok()
        .assert_json_path("data.lines.0.total_net", "45.00")
        .assert_json_path("data.lines.0.total_gross", "52.65")
        .assert_json_path("data.lines.0.item", Value::Null);

    Ok(())
}

#[laravel::test]
async fn adds_up_the_work_order(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;
    add_part(&app, &user, &order, &item("Лежај", "6.50").await?, "2")
        .await
        .assert_ok();

    app.post(lines_url(&order))
        .acting_as(&user)
        .json(labor("Замјена лежаја", 1.5, 30.0))
        .await
        .assert_json_path(
            "data.totals",
            json!({ "net": "56.11", "vat": "9.54", "gross": "65.65" }),
        )
        .assert_json_path("data.lines.1.description", "Замјена лежаја");

    Ok(())
}

#[laravel::test]
async fn keeps_a_lines_vat_rate_when_the_business_rate_changes(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;
    let added = add_part(&app, &user, &order, &item("Ротор", "11.70").await?, "1").await;
    let id = added.json()["data"]["lines"][0]["id"].clone();
    business(json!({ "vat_rate": 20 })).await?;

    let response = app
        .put(format!("{}/{id}", lines_url(&order)))
        .acting_as(&user)
        .json(json!({ "quantity": 1, "price": 23.40, "price_includes_vat": true }))
        .await;

    response
        .assert_ok()
        .assert_json_path("data.lines.0.vat_rate", "17.00")
        .assert_json_path("data.lines.0.unit_price_net", "20.00");
    assert_described(&response, "work-orders.lines.update");

    Ok(())
}

#[laravel::test]
async fn charges_no_vat_outside_the_vat_system(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;

    add_part(&app, &user, &order, &item("Лежај", "10.00").await?, "3")
        .await
        .assert_json_path("data.lines.0.vat_rate", "0.00")
        .assert_json_path(
            "data.totals",
            json!({ "net": "30.00", "vat": "0.00", "gross": "30.00" }),
        );

    Ok(())
}

#[laravel::test]
async fn validates_a_line_by_its_kind(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;
    let post = |data: Value| app.post(lines_url(&order)).acting_as(&user).json(data);

    post(json!({ "kind": "part", "quantity": 1, "price": 1 }))
        .await
        .assert_exact_json(json!({
            "message": "Поље артикал је обавезно.",
            "errors": { "item_id": ["Поље артикал је обавезно."] },
        }));
    post(json!({ "kind": "labor", "quantity": 1, "price": 1 }))
        .await
        .assert_exact_json(json!({
            "message": "Поље опис је обавезно.",
            "errors": { "description": ["Поље опис је обавезно."] },
        }));
    post(json!({ "kind": "labor", "description": "Рад", "quantity": 0, "price": 1.234 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["quantity", "price"]);
    post(json!({ "kind": "tool", "quantity": 1, "price": 1 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["kind"]);

    Ok(())
}

#[laravel::test]
async fn wont_put_an_archived_item_on_a_work_order(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;
    let mut archived = item("Лежај", "10.00").await?;
    update!(archived {
        deleted_at: laravel::now()
    })
    .await?;

    app.post(lines_url(&order))
        .acting_as(&user)
        .json(json!({ "kind": "part", "item_id": archived.id, "quantity": 1, "price": 1 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["item_id"]);

    Ok(())
}

#[laravel::test]
async fn changes_a_line_only_through_its_own_work_order(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;
    let line = labor_line(&work_order().await?).await?;
    let url = format!("{}/{}", lines_url(&order), line.id);

    app.put(&url)
        .acting_as(&user)
        .json(json!({ "quantity": 2, "price": 1 }))
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn lets_a_technician_add_labor(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Technician).await?;
    let order = work_order().await?;

    app.post(lines_url(&order))
        .acting_as(&user)
        .json(json!({ "kind": "labor", "description": "Дијагностика", "quantity": 1, "price": 20 }))
        .await
        .assert_ok()
        .assert_json_count_at("data.lines", 1);

    Ok(())
}

#[laravel::test]
async fn needs_labors_description_on_an_edit_and_removes_a_line(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Technician).await?;
    let order = work_order().await?;
    app.post(lines_url(&order))
        .acting_as(&user)
        .json(labor("Дијагностика", 1.0, 20.0))
        .await;
    let response = app
        .post(lines_url(&order))
        .acting_as(&user)
        .json(labor("Замјена прекидача", 1.0, 15.0))
        .await;
    let id = response.json()["data"]["lines"][1]["id"].clone();

    app.put(format!("{}/{id}", lines_url(&order)))
        .acting_as(&user)
        .json(json!({ "quantity": 2, "price": 15 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["description"]);

    let removed = app
        .delete(format!(
            "{}/{}",
            lines_url(&order),
            response.json()["data"]["lines"][0]["id"]
        ))
        .acting_as(&user)
        .await;
    removed
        .assert_ok()
        .assert_json_count_at("data.lines", 1)
        .assert_json_path("data.lines.0.description", "Замјена прекидача");
    assert_described(&removed, "work-orders.lines.destroy");
    let positions: Vec<i32> = WorkOrderLine::query()
        .filter(WorkOrderLine::order_id.eq(order.id))
        .pluck(WorkOrderLine::position)
        .await?;
    assert_eq!(positions, [2]);

    Ok(())
}

/// The bodies the PHP version's validator gave, from `WorkOrderLineRequest`'s rules, which depend on the kind
/// (ideas/019).
#[laravel::test]
async fn words_the_line_errors_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let order = work_order().await?;
    let post = |data: Value| app.post(lines_url(&order)).acting_as(&user).json(data);

    post(json!({})).await.assert_unprocessable().assert_exact_json(json!({
        "message": "Поље врста ставке је обавезно. (и још 2 грешака)",
        "errors": {
            "kind": ["Поље врста ставке је обавезно."],
            "quantity": ["Поље количина је обавезно."],
            "price": ["Поље цијена је обавезно."],
        },
    }));
    post(json!({
        "kind": "labor",
        "description": "d".repeat(501),
        "quantity": 0,
        "price": 1.234,
        "expected_on": "sutra",
    }))
    .await
    .assert_exact_json(json!({
        "message": "Поље опис мора садржати мање од 500 карактера. (и још 3 грешака)",
        "errors": {
            "description": ["Поље опис мора садржати мање од 500 карактера."],
            "quantity": ["Поље количина мора да буде већи од 0."],
            "price": ["Цијена мора имати 0-2 децималних места."],
            "expected_on": ["Поље очекује се није важећи датум."],
        },
    }));
    post(json!({ "kind": "tool", "quantity": "abc", "price": -1 }))
        .await
        .assert_exact_json(json!({
            "message": "Вредност поља врста ставке није у листи дозвољених вредности. (и још 4 грешака)",
            "errors": {
                "kind": ["Вредност поља врста ставке није у листи дозвољених вредности."],
                "quantity": [
                    "Поље количина мора бити број.",
                    "Поље количина мора да буде већи од 0.",
                    "Количина мора имати 0-3 децималних места.",
                ],
                "price": ["Поље цијена мора бити најмање 0."],
            },
        }));
    post(json!({ "kind": "part", "item_id": 999999, "quantity": 1000001, "price": 100000000 }))
        .await
        .assert_exact_json(json!({
            "message": "Одабрано поље артикал није валидно. (и још 2 грешака)",
            "errors": {
                "item_id": ["Одабрано поље артикал није валидно."],
                "quantity": ["Поље количина мора бити мање од 1000000."],
                "price": ["Поље цијена мора бити мање од 99999999.99."],
            },
        }));

    let english = create!(User::factory() { language: Language::English }).await?;
    assign_role(&english, Role::FrontDesk).await?;
    app.post(lines_url(&order))
        .acting_as(&english)
        .json(json!({}))
        .await
        .assert_exact_json(json!({
            "message": "The line type field is required. (and 2 more errors)",
            "errors": {
                "kind": ["The line type field is required."],
                "quantity": ["The quantity field is required."],
                "price": ["The price field is required."],
            },
        }));

    Ok(())
}

async fn fee_setting(app: &Application, user: &User, data: Value) {
    app.put("/api/settings/diagnostic-fee")
        .acting_as(user)
        .json(data)
        .await
        .assert_ok();
}

async fn order_of(app: &Application, user: &User, order: &WorkOrder) -> Value {
    app.get(format!("/api/work-orders/{}", order.id))
        .acting_as(user)
        .await
        .json()["data"]
        .clone()
}

#[laravel::test]
async fn needs_an_amount_to_charge_the_fee_and_answers_with_both_amounts(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::Owner).await?;
    let put = |data: Value| app.put("/api/settings/diagnostic-fee").acting_as(&user).json(data);

    put(json!({})).await.assert_exact_json(json!({
        "message": "Поље наплата дијагностике је обавезно.",
        "errors": { "enabled": ["Поље наплата дијагностике је обавезно."] },
    }));
    put(json!({ "enabled": true })).await.assert_exact_json(json!({
        "message": "Поље цијена дијагностике је обавезно када се прихвати наплата дијагностике.",
        "errors": { "price": ["Поље цијена дијагностике је обавезно када се прихвати наплата дијагностике."] },
    }));
    put(json!({ "enabled": false, "price": -1.555 }))
        .await
        .assert_exact_json(json!({
            "message": "Поље цијена дијагностике мора бити најмање 0. (и још 1 грешака)",
            "errors": {
                "price": ["Поље цијена дијагностике мора бити најмање 0.", "Цијена дијагностике мора имати 0-2 децималних места."],
            },
        }));

    let response = put(json!({ "enabled": true, "price": 25, "price_includes_vat": true })).await;
    response
        .assert_ok()
        .assert_json_path("data.price_net", "21.37")
        .assert_json_path("data.price_gross", "25.00");
    assert_described(&response, "settings.diagnostic-fee.update");
    let shown = app.get("/api/settings/diagnostic-fee").acting_as(&user).await;
    shown.assert_ok().assert_json_path("data.enabled", true);
    assert_described(&shown, "settings.diagnostic-fee.show");
    assert_eq!(
        Setting::read("work_orders.diagnostic_fee").await?.get("price"),
        Some(&json!("25"))
    );

    Ok(())
}

#[laravel::test]
async fn gives_new_work_orders_no_fee_while_its_off(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Owner).await?;

    let order = order_of(&app, &user, &work_order().await?).await;

    assert_eq!(order["diagnostic_fee"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn copies_the_fee_at_intake_and_charges_it_while_there_are_no_lines(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::Owner).await?;
    fee_setting(
        &app,
        &user,
        json!({ "enabled": true, "price": 25, "price_includes_vat": true }),
    )
    .await;
    let order = work_order().await?;

    let data = order_of(&app, &user, &order).await;
    assert_eq!(
        data["diagnostic_fee"],
        json!({ "price_net": "21.37", "price_gross": "25.00", "price_includes_vat": true, "applies": true, "choice": null })
    );
    assert_eq!(
        data["totals"],
        json!({ "net": "21.37", "vat": "3.63", "gross": "25.00" })
    );

    labor_line(&order).await?;

    let data = order_of(&app, &user, &order).await;
    assert_eq!(data["diagnostic_fee"]["applies"], json!(false));
    assert_eq!(data["totals"]["gross"], json!("11.70"));

    Ok(())
}

#[laravel::test]
async fn keeps_the_amount_a_work_order_was_taken_in_with(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::Owner).await?;
    fee_setting(
        &app,
        &user,
        json!({ "enabled": true, "price": 25, "price_includes_vat": true }),
    )
    .await;
    let order = work_order().await?;
    fee_setting(
        &app,
        &user,
        json!({ "enabled": true, "price": 40, "price_includes_vat": true }),
    )
    .await;

    assert_eq!(
        order_of(&app, &user, &order).await["diagnostic_fee"]["price_gross"],
        json!("25.00")
    );
    assert_eq!(
        order_of(&app, &user, &work_order().await?).await["diagnostic_fee"]["price_gross"],
        json!("40.00")
    );

    Ok(())
}

#[laravel::test]
async fn charges_or_waives_the_fee_as_the_shop_chooses_or_goes_back_to_automatic(
    app: Application,
) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::Owner).await?;
    fee_setting(
        &app,
        &user,
        json!({ "enabled": true, "price": 25, "price_includes_vat": true }),
    )
    .await;
    let order = work_order().await?;
    labor_line(&order).await?;
    let fee = format!("/api/work-orders/{}/diagnostic-fee", order.id);
    let choose = |applies: Value| app.put(&fee).acting_as(&user).json(json!({ "applies": applies }));

    let charged = choose(json!(true)).await;
    charged
        .assert_ok()
        .assert_json_path("data.diagnostic_fee.applies", true)
        .assert_json_path("data.totals.gross", "36.70");
    assert_described(&charged, "work-orders.diagnostic-fee");

    choose(json!(false))
        .await
        .assert_json_path("data.diagnostic_fee.applies", false);
    WorkOrderLine::query()
        .filter(WorkOrderLine::order_id.eq(order.id))
        .delete()
        .await?;
    assert_eq!(
        order_of(&app, &user, &order).await["diagnostic_fee"]["applies"],
        json!(false)
    );

    choose(Value::Null)
        .await
        .assert_json_path("data.diagnostic_fee.applies", true)
        .assert_json_path("data.diagnostic_fee.choice", Value::Null);
    app.put(&fee)
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_exact_json(json!({
            "message": "Поље applies мора да буде присутно.",
            "errors": { "applies": ["Поље applies мора да буде присутно."] },
        }));

    Ok(())
}

#[laravel::test]
async fn charges_todays_fee_on_a_work_order_taken_in_while_it_was_off_but_not_while_its_still_off(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::Owner).await?;
    let order = work_order().await?;
    let fee = format!("/api/work-orders/{}/diagnostic-fee", order.id);

    app.put(&fee)
        .acting_as(&user)
        .json(json!({ "applies": true }))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("applies", "Дијагностика се не наплаћује")]);

    fee_setting(
        &app,
        &user,
        json!({ "enabled": true, "price": 20, "price_includes_vat": true }),
    )
    .await;

    app.put(&fee)
        .acting_as(&user)
        .json(json!({ "applies": true }))
        .await
        .assert_ok()
        .assert_json_path("data.diagnostic_fee.price_gross", "20.00");

    Ok(())
}
