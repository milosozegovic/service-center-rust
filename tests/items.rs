mod common;

use app::actions::inventory::{Delivery, Line, receive_stock};
use app::actions::work::{Intake, create_work_order};
use app::enums::core::Role;
use app::enums::work::{LineKind, WorkStage};
use app::models::User;
use app::models::core::{Location, Setting};
use app::models::crm::Asset;
use app::models::inventory::{Category, Item, Unit};
use app::models::work::{WorkOrder, WorkOrderLine, WorkOrderStatus};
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

async fn vat_payer(rate: i64) -> laravel::Result<()> {
    let mut business = Setting::read("business").await?;
    business.insert("vat_payer".to_owned(), Value::from(true));
    business.insert("vat_rate".to_owned(), Value::from(rate));

    Setting::write("business", Value::Object(business)).await
}

async fn main_location() -> laravel::Result<Location> {
    Location::query()
        .filter(Location::archived_at.is_null())
        .order_by(Location::position)
        .order_by(Location::id)
        .first_or_fail()
        .await
}

/// The PHP tests' `item()`: an item in the first unit, with its own part number unless it's given.
async fn item(name: &str, part_number: &str) -> laravel::Result<Item> {
    let unit = Unit::query()
        .order_by(Unit::position)
        .order_by(Unit::id)
        .first_or_fail()
        .await?;

    create!(Item {
        name,
        unit_id: unit.id,
        part_number,
    })
    .await
}

async fn receive(item: &Item, quantity: &str) -> laravel::Result<()> {
    receive_stock(
        Delivery {
            location_id: main_location().await?.id,
            supplier_id: None,
            document_number: None,
            notes: None,
        },
        vec![Line {
            item_id: item.id,
            quantity: quantity.parse()?,
            unit_cost: Some("5.00".parse()?),
        }],
        None,
    )
    .await?;

    Ok(())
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

/// A part line, written as Phase 8's line endpoint will write it.
async fn part(order: &WorkOrder, item: &Item) -> laravel::Result<WorkOrderLine> {
    let decimal = |text: &str| text.parse::<Decimal>();

    create!(WorkOrderLine {
        order_id: order.id,
        kind: LineKind::Part,
        item_id: Some(item.id),
        quantity: decimal("1")?,
        unit_price_net: decimal("8.55")?,
        unit_price_gross: decimal("10.00")?,
        price_includes_vat: true,
        vat_rate: decimal("17")?,
    })
    .await
}

async fn status_in(stage: WorkStage) -> laravel::Result<WorkOrderStatus> {
    WorkOrderStatus::query()
        .filter(WorkOrderStatus::stage.eq(stage) & WorkOrderStatus::archived_at.is_null())
        .order_by(WorkOrderStatus::position)
        .order_by(WorkOrderStatus::id)
        .first_or_fail()
        .await
}

fn new_item(more: Value) -> Value {
    let mut item = json!({
        "name": "Угљене четкице CB-325",
        "unit": "ком",
        "manufacturer": "Makita",
        "part_number": "191962-2",
        "price": 14.90,
        "price_includes_vat": true,
    });
    item.as_object_mut()
        .expect("an object")
        .extend(more.as_object().cloned().unwrap_or_default());

    item
}

fn names(response: &TestResponse) -> Vec<String> {
    response.json()["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["name"].as_str().map(str::to_owned))
        .collect()
}

#[laravel::test]
async fn adds_an_item_with_both_amounts_of_its_price(app: Application) -> laravel::Result<()> {
    vat_payer(17).await?;
    let user = signed_in(Role::FrontDesk).await?;

    let response = app.post("/api/items").acting_as(&user).json(new_item(json!({}))).await;

    response
        .assert_created()
        .assert_json_path("data.price_net", "12.74")
        .assert_json_path("data.price_gross", "14.90")
        .assert_json_path("data.sku", Value::Null)
        .assert_json_path("data.unit", "ком")
        .assert_json_path("data.stock_levels", json!([]))
        .assert_json_path("data.last_purchase", Value::Null);
    assert_described(&response, "items.store");

    Ok(())
}

#[laravel::test]
async fn needs_a_name_a_unit_and_a_part_number_but_not_a_code(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;

    app.post("/api/items")
        .acting_as(&user)
        .json(json!({ "sku": "" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name", "unit", "part_number"])
        .assert_valid(&["sku"]);

    Ok(())
}

#[laravel::test]
async fn finds_a_unit_by_name_in_either_script_and_adds_a_new_category(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let units = Unit::query().count().await?;

    let first = app
        .post("/api/items")
        .acting_as(&user)
        .json(new_item(json!({ "unit": "KOM", "category": "Четкице" })))
        .await;
    let second = app
        .post("/api/items")
        .acting_as(&user)
        .json(new_item(json!({ "unit": "kom", "category": "ČETKICE" })))
        .await;

    first
        .assert_created()
        .assert_json_path("data.unit", "ком")
        .assert_json_path("data.category", "Четкице");
    second.assert_created().assert_json_path("data.category", "Четкице");
    assert_eq!(Category::query().count().await?, 1);
    assert_eq!(Unit::query().count().await?, units);

    Ok(())
}

#[laravel::test]
async fn adds_a_new_unit_last_in_the_list(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;

    app.post("/api/items")
        .acting_as(&user)
        .json(new_item(json!({ "unit": "пар" })))
        .await
        .assert_created()
        .assert_json_path("data.unit", "пар");

    let units = app.get("/api/units").acting_as(&user).await;
    units.assert_ok();
    assert_described(&units, "units.index");
    let listed: Vec<Value> = units.json()["data"].as_array().cloned().unwrap_or_default();
    assert_eq!(listed.last().map(|unit| unit["name"].clone()), Some(json!("пар")));

    Ok(())
}

#[laravel::test]
async fn keeps_codes_unique_whatever_their_case_but_frees_an_archived_items_code(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let post = |sku: &str| {
        app.post("/api/items")
            .acting_as(&user)
            .json(new_item(json!({ "sku": sku })))
    };

    post("CB-325").await.assert_created();
    post("cb-325").await.assert_unprocessable().assert_exact_json(json!({
        "message": "Поље шифра већ постоји.",
        "errors": { "sku": ["Поље шифра већ постоји."] },
    }));

    let mut taken = Item::query().filter(Item::sku.eq("CB-325")).first_or_fail().await?;
    update!(taken {
        deleted_at: laravel::now()
    })
    .await?;

    post("cb-325").await.assert_created();

    Ok(())
}

#[laravel::test]
async fn keeps_its_own_code_on_an_edit(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let id = app
        .post("/api/items")
        .acting_as(&user)
        .json(new_item(json!({ "sku": "CB-325", "category": "Четкице" })))
        .await
        .json()["data"]["id"]
        .as_u64()
        .expect("an id");

    let response = app
        .put(format!("/api/items/{id}"))
        .acting_as(&user)
        .json(new_item(
            json!({ "sku": "cb-325", "name": "Четкице CB-325", "price": null }),
        ))
        .await;

    response
        .assert_ok()
        .assert_json_path("data.sku", "cb-325")
        .assert_json_path("data.price_net", Value::Null)
        .assert_json_path("data.price_includes_vat", Value::Null)
        .assert_json_path("data.category", Value::Null);
    assert_described(&response, "items.update");

    // as PHP's fill: what an edit leaves out keeps its value, apart from the category and price
    app.put(format!("/api/items/{id}"))
        .acting_as(&user)
        .json(json!({ "name": "Четкице", "unit": "ком", "part_number": "191962-2", "category": "Четкице" }))
        .await
        .assert_ok()
        .assert_json_path("data.manufacturer", "Makita")
        .assert_json_path("data.sku", "cb-325")
        .assert_json_path("data.category", "Четкице");

    Ok(())
}

#[laravel::test]
async fn finds_items_with_the_same_part_number_however_it_was_typed(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    item("Ротор", "1.2.3.4567").await?;
    item("Статор", "7654321").await?;

    let response = app.get("/api/items?part_number=1234567").acting_as(&user).await;

    response.assert_ok();
    assert_eq!(names(&response), ["Ротор"]);
    assert_described(&response, "items.index");

    Ok(())
}

#[laravel::test]
async fn searches_names_part_numbers_codes_and_barcodes(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let mut switch = item("Прекидач TG-73", "651247-1").await?;
    update!(switch {
        sku: "1007",
        barcode: "8600123"
    })
    .await?;
    item("Лежај 608ZZ", "608ZZ").await?;

    for search in ["prekidac", "6512471", "651 247 1", "1007", "8600123"] {
        let response = app
            .get(format!("/api/items?search={}", search.replace(' ', "%20")))
            .acting_as(&user)
            .await;

        assert_eq!(names(&response), ["Прекидач TG-73"], "{search}");
    }

    Ok(())
}

#[laravel::test]
async fn sorts_by_manufacturer_then_name_and_by_part_number(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    for (name, manufacturer, part_number) in [
        ("Ротор", Some("Makita"), "516736-2"),
        ("Прекидач", Some("Bosch"), "2607200180"),
        ("Кабл", None, "H07RN-F"),
        ("Ланац", Some("Bosch"), "1.6.1"),
    ] {
        let mut item = item(name, part_number).await?;
        update!(item {
            manufacturer: manufacturer
        })
        .await?;
    }
    let sorted = async |sort: &str| names(&app.get(format!("/api/items?sort={sort}")).acting_as(&user).await);

    assert_eq!(sorted("manufacturer").await, ["Ланац", "Прекидач", "Ротор", "Кабл"]);
    assert_eq!(sorted("-manufacturer").await, ["Ротор", "Ланац", "Прекидач", "Кабл"]);
    assert_eq!(sorted("part_number").await, ["Ланац", "Прекидач", "Ротор", "Кабл"]);
    assert_eq!(sorted("name").await, ["Кабл", "Ланац", "Прекидач", "Ротор"]);

    Ok(())
}

#[laravel::test]
async fn lists_the_stock_at_all_locations_or_one_and_only_what_is_in_stock(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Technician).await?;
    let brushes = item("Четкице", "CB-325").await?;
    item("Лежај", "608ZZ").await?;
    receive(&brushes, "2.5").await?;
    let branch = create!(Location {
        name: "Филијала",
        position: 2
    })
    .await?;

    let all = app.get("/api/items?in_stock=1").acting_as(&user).await;
    all.assert_ok()
        .assert_json_path("data.0.stock", "2.500")
        .assert_json_path("data.0.reserved", "0.000");
    assert_eq!(names(&all), ["Четкице"]);
    let at_branch = app
        .get(format!("/api/items?location_id={}&sort=-stock", branch.id))
        .acting_as(&user)
        .await;
    assert_eq!(names(&at_branch), ["Лежај", "Четкице"]);
    at_branch.assert_json_path("data.1.stock", "0.000");

    Ok(())
}

#[laravel::test]
async fn refuses_a_bad_list_query(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Technician).await?;

    app.get("/api/items?sort=price&in_stock=yes&category_id=x&per_page=101")
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_invalid(&["sort", "in_stock", "category_id", "per_page"]);

    Ok(())
}

#[laravel::test]
async fn shows_stock_reserved_and_available_at_each_location_and_the_last_purchase(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::Technician).await?;
    let item = item("Лежај 6201-2RS", "6201-2RS").await?;
    receive(&item, "3").await?;
    let order = work_order().await?;
    part(&order, &item).await?;

    let response = app.get(format!("/api/items/{}", item.id)).acting_as(&user).await;

    response
        .assert_ok()
        .assert_json_path("data.stock_levels.0.quantity", "3.000")
        .assert_json_path("data.stock_levels.0.reserved", "1.000")
        .assert_json_path("data.stock_levels.0.available", "2.000")
        .assert_json_path("data.reserved_by.0.number", order.number.as_str())
        .assert_json_path("data.reserved_by.0.quantity", "1.000")
        .assert_json_path("data.last_purchase.unit_cost", "5.00")
        .assert_json_path("data.last_purchase.supplier", Value::Null);
    assert_described(&response, "items.show");

    let listed = app.get("/api/items").acting_as(&user).await;
    listed.assert_json_path("data.0.reserved", "1.000");

    Ok(())
}

#[laravel::test]
async fn wont_archive_an_item_with_stock_until_its_corrected_to_zero(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Owner).await?;
    let item = item("Ротор", "516736-2").await?;
    receive(&item, "3").await?;
    let url = format!("/api/items/{}", item.id);

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Артикал још има стање. Прво га сведите на нулу корекцијом стања.",
            "errors": { "item": ["Артикал још има стање. Прво га сведите на нулу корекцијом стања."] },
        }));

    app.post(format!("{url}/adjustments"))
        .acting_as(&user)
        .json(json!({ "location_id": main_location().await?.id, "reason": "count", "quantity": 0 }))
        .await
        .assert_created();

    app.delete(&url).acting_as(&user).await.assert_no_content();
    app.get(&url).acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn wont_archive_an_item_reserved_on_an_open_work_order(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let item = item("Ротор", "516736-2").await?;
    let order = work_order().await?;
    let line = part(&order, &item).await?;
    let url = format!("/api/items/{}", item.id);

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("item", "резервисан на отвореном радном налогу")]);

    line.delete().await?;
    app.delete(&url).acting_as(&user).await.assert_no_content();

    Ok(())
}

#[laravel::test]
async fn archives_an_item_used_on_a_finished_work_order_once_its_stock_is_zero(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let item = item("Ротор", "516736-2").await?;
    receive(&item, "1").await?;
    let order = work_order().await?;
    part(&order, &item).await?;

    app.post(format!("/api/work-orders/{}/status", order.id))
        .acting_as(&user)
        .json(json!({ "status_id": status_in(WorkStage::Done).await?.id }))
        .await
        .assert_ok();

    app.delete(format!("/api/items/{}", item.id))
        .acting_as(&user)
        .await
        .assert_no_content();

    Ok(())
}

#[laravel::test]
async fn lists_the_categories_by_name_in_the_alphabet(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Accountant).await?;
    for name in ["Чешљеви", "Ћилими", "Лежајеви"] {
        create!(Category { name }).await?;
    }

    let response = app.get("/api/item-categories").acting_as(&user).await;

    response.assert_ok();
    assert_eq!(names(&response), ["Лежајеви", "Ћилими", "Чешљеви"]);
    assert_described(&response, "item-categories.index");

    Ok(())
}

/// The bodies the PHP version's validator gave, from `ItemRequest`'s rules (ideas/018).
#[laravel::test]
async fn words_the_item_errors_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let post = |data: Value| app.post("/api/items").acting_as(&user).json(data);
    let priced = |price: Value| json!({ "name": "Лежај", "unit": "ком", "part_number": "608ZZ", "price": price });

    post(json!({})).await.assert_unprocessable().assert_exact_json(json!({
        "message": "Поље назив је обавезно. (и још 2 грешака)",
        "errors": {
            "name": ["Поље назив је обавезно."],
            "unit": ["Поље јединица мјере је обавезно."],
            "part_number": ["Поље каталошки број је обавезно."],
        },
    }));
    post(json!({
        "name": "n".repeat(256),
        "unit": "u".repeat(21),
        "category": "c".repeat(101),
        "manufacturer": "m".repeat(101),
        "part_number": "p".repeat(101),
        "sku": "s".repeat(51),
        "barcode": "b".repeat(51),
        "compatible_models": "x".repeat(501),
        "price": 12.345,
        "notes": "n".repeat(5001),
    }))
    .await
    .assert_unprocessable()
    .assert_exact_json(json!({
        "message": "Поље назив мора садржати мање од 255 карактера. (и још 9 грешака)",
        "errors": {
            "name": ["Поље назив мора садржати мање од 255 карактера."],
            "unit": ["Поље јединица мјере мора садржати мање од 20 карактера."],
            "category": ["Поље категорија мора садржати мање од 100 карактера."],
            "manufacturer": ["Поље произвођач мора садржати мање од 100 карактера."],
            "part_number": ["Поље каталошки број мора садржати мање од 100 карактера."],
            "sku": ["Поље шифра мора садржати мање од 50 карактера."],
            "barcode": ["Поље бар-код мора садржати мање од 50 карактера."],
            "compatible_models": ["Поље одговара моделима мора садржати мање од 500 карактера."],
            "price": ["Продајна цијена мора имати 0-2 децималних места."],
            "notes": ["Поље напомена мора садржати мање од 5000 карактера."],
        },
    }));
    post(priced(json!("abc"))).await.assert_exact_json(json!({
        "message": "Поље продајна цијена мора бити број. (и још 1 грешака)",
        "errors": {
            "price": ["Поље продајна цијена мора бити број.", "Продајна цијена мора имати 0-2 децималних места."],
        },
    }));
    post(priced(json!(-1))).await.assert_exact_json(json!({
        "message": "Поље продајна цијена мора бити најмање 0.",
        "errors": { "price": ["Поље продајна цијена мора бити најмање 0."] },
    }));
    post(priced(json!(100000000))).await.assert_exact_json(json!({
        "message": "Поље продајна цијена мора бити мање од 99999999.99.",
        "errors": { "price": ["Поље продајна цијена мора бити мање од 99999999.99."] },
    }));

    Ok(())
}
