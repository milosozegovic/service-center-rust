mod common;

use app::actions::work::{Intake, create_work_order};
use app::enums::core::{Language, Role};
use app::enums::work::LineKind;
use app::models::User;
use app::models::core::Location;
use app::models::crm::Asset;
use app::models::inventory::{Item, StockLevel, Supplier, Unit};
use app::models::work::{WorkOrder, WorkOrderLine};
use app::testing::assign_role;
use common::assert_described;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::Value;

async fn signed_in(role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    assign_role(&user, role).await?;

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

async fn item(name: &str) -> laravel::Result<Item> {
    let unit = Unit::query()
        .order_by(Unit::position)
        .order_by(Unit::id)
        .first_or_fail()
        .await?;

    create!(Item {
        name,
        unit_id: unit.id,
        part_number: format!("PN-{name}"),
    })
    .await
}

/// Stock at a location, as the ledger's balance says.
async fn stock_of(item: &Item, location: &Location) -> laravel::Result<String> {
    let level = StockLevel::query()
        .filter(StockLevel::item_id.eq(item.id) & StockLevel::location_id.eq(location.id))
        .first()
        .await?;

    Ok(level
        .map(|level| level.quantity.with_scale(3).to_string())
        .unwrap_or_else(|| "0.000".to_owned()))
}

fn column(response: &laravel::testing::TestResponse, path: &str) -> Vec<Value> {
    response.json()["data"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| row.pointer(path).cloned().unwrap_or(Value::Null))
        .collect()
}

#[laravel::test]
async fn receives_goods_into_stock_line_by_line_and_totals_the_receipt(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let (brushes, bearing) = (item("Четкице").await?, item("Лежај").await?);
    let supplier = create!(Supplier {
        name: "Алат-Промет д.о.о."
    })
    .await?;
    let location = main_location().await?;

    let response = app
        .post("/api/receipts")
        .acting_as(&user)
        .json(json!({
            "supplier_id": supplier.id,
            "document_number": "UF-1234/26",
            "lines": [
                { "item_id": brushes.id, "quantity": 10, "unit_cost": 4.35 },
                { "item_id": bearing.id, "quantity": 2.5, "unit_cost": 0.33 },
            ],
        }))
        .await;

    // each line rounded to the fening, then added up: 43,50 + 0,83 (0,825)
    response
        .assert_created()
        .assert_json_path("data.total", "44.33")
        .assert_json_path("data.line_count", 2)
        .assert_json_path("data.lines.0.total", "43.50")
        .assert_json_path("data.lines.1.total", "0.83")
        .assert_json_path("data.lines.1.quantity", "2.500")
        .assert_json_path("data.location.id", location.id)
        .assert_json_path("data.supplier.name", "Алат-Промет д.о.о.")
        .assert_json_path("data.user", user.name.as_str());
    assert_described(&response, "receipts.store");
    assert_eq!(stock_of(&brushes, &location).await?, "10.000");
    assert_eq!(stock_of(&bearing, &location).await?, "2.500");

    app.get(format!("/api/items/{}", brushes.id))
        .acting_as(&user)
        .await
        .assert_json_path("data.last_purchase.unit_cost", "4.35")
        .assert_json_path("data.last_purchase.supplier", "Алат-Промет д.о.о.");

    Ok(())
}

#[laravel::test]
async fn records_each_receipt_in_the_items_history_with_the_balance_after_it(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let brushes = item("Четкице").await?;

    for quantity in [3, 2] {
        app.post("/api/receipts")
            .acting_as(&user)
            .json(json!({ "lines": [{ "item_id": brushes.id, "quantity": quantity }] }))
            .await
            .assert_created()
            .assert_json_path("data.total", "0.00")
            .assert_json_path("data.lines.0.total", Value::Null);
    }

    let response = app
        .get(format!("/api/items/{}/movements", brushes.id))
        .acting_as(&user)
        .await;

    response.assert_ok();
    assert_eq!(column(&response, "/type"), [json!("receipt"), json!("receipt")]);
    assert_eq!(column(&response, "/quantity"), [json!("2.000"), json!("3.000")]);
    assert_eq!(column(&response, "/balance_after"), [json!("5.000"), json!("3.000")]);
    assert_described(&response, "items.movements");

    Ok(())
}

#[laravel::test]
async fn keeps_stock_per_location(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let brushes = item("Четкице").await?;
    let branch = create!(Location {
        name: "Филијала",
        position: 2
    })
    .await?;

    app.post("/api/receipts")
        .acting_as(&user)
        .json(json!({ "location_id": branch.id, "lines": [{ "item_id": brushes.id, "quantity": 4 }] }))
        .await
        .assert_created();

    assert_eq!(stock_of(&brushes, &branch).await?, "4.000");
    assert_eq!(stock_of(&brushes, &main_location().await?).await?, "0.000");
    app.get(format!(
        "/api/items/{}/movements?location_id={}",
        brushes.id,
        main_location().await?.id
    ))
    .acting_as(&user)
    .await
    .assert_json_path("meta.total", 0);

    Ok(())
}

#[laravel::test]
async fn needs_lines_with_an_item_and_a_quantity_from_an_active_supplier(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let closed = create!(Supplier {
        name: "Стари добављач",
        archived_at: laravel::now()
    })
    .await?;

    app.post("/api/receipts")
        .acting_as(&user)
        .json(json!({ "supplier_id": closed.id, "lines": [] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["supplier_id", "lines"]);
    app.post("/api/receipts")
        .acting_as(&user)
        .json(json!({ "lines": [{ "item_id": 0, "quantity": 0, "unit_cost": 1.234 }] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["lines.0.item_id", "lines.0.quantity", "lines.0.unit_cost"]);

    Ok(())
}

#[laravel::test]
async fn lists_receipts_newest_first_and_finds_them_by_supplier_or_document_number(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::Accountant).await?;
    let brushes = item("Четкице").await?;
    let supplier = create!(Supplier {
        name: "Алат-Промет д.о.о."
    })
    .await?;
    let owner = signed_in(Role::Owner).await?;
    for (supplier, document) in [(Some(supplier.id), "UF-1234/26"), (None, "OTP 77")] {
        app.post("/api/receipts")
            .acting_as(&owner)
            .json(json!({
                "supplier_id": supplier,
                "document_number": document,
                "lines": [{ "item_id": brushes.id, "quantity": 2, "unit_cost": 1.25 }],
            }))
            .await;
    }
    let documents = async |query: &str| {
        let response = app.get(format!("/api/receipts{query}")).acting_as(&user).await;
        column(&response, "/document_number")
    };

    let response = app.get("/api/receipts").acting_as(&user).await;
    response.assert_ok();
    assert_described(&response, "receipts.index");
    assert_eq!(documents("").await, [json!("OTP 77"), json!("UF-1234/26")]);
    assert_eq!(documents("?search=alat").await, [json!("UF-1234/26")]);
    assert_eq!(documents("?search=uf-1234").await, [json!("UF-1234/26")]);
    assert_eq!(documents("?search=otp77").await, [json!("OTP 77")]);
    assert_eq!(
        documents(&format!("?supplier_id={}", supplier.id)).await,
        [json!("UF-1234/26")]
    );

    let id = response.json()["data"][1]["id"].as_u64().expect("an id");
    let receipt = app.get(format!("/api/receipts/{id}")).acting_as(&user).await;
    receipt
        .assert_ok()
        .assert_json_path("data.lines.0.item.name", "Четкице")
        .assert_json_path("data.lines.0.item.unit", "ком");
    assert_described(&receipt, "receipts.show");

    Ok(())
}

#[laravel::test]
async fn sums_the_list_totals_as_the_lines_are_rounded(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let (brushes, bearing) = (item("Четкице").await?, item("Лежај").await?);

    app.post("/api/receipts")
        .acting_as(&user)
        .json(json!({
            "lines": [
                { "item_id": brushes.id, "quantity": 2.5, "unit_cost": 0.33 },
                { "item_id": bearing.id, "quantity": 2.5, "unit_cost": 0.33 },
                { "item_id": bearing.id, "quantity": 1 },
            ],
        }))
        .await
        .assert_created()
        .assert_json_path("data.total", "1.66");

    app.get("/api/receipts")
        .acting_as(&user)
        .await
        .assert_json_path("data.0.total", "1.66")
        .assert_json_path("data.0.line_count", 3)
        .assert_json_missing_path("data.0.lines");

    Ok(())
}

/// Ordered parts of the item at the location are marked arrived, oldest first, as far as the quantity covers each
/// (PHP log 019).
#[laravel::test]
async fn marks_ordered_parts_as_arrived(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let bearing = item("Лежај").await?;
    let mut lines = Vec::new();
    for (quantity, days_ago) in [("2", 3), ("1", 1)] {
        let order = work_order().await?;
        let ordered_at = laravel::now().saturating_sub(days_ago.days());
        lines.push(
            create!(WorkOrderLine {
                order_id: order.id,
                kind: LineKind::Part,
                item_id: Some(bearing.id),
                quantity: quantity.parse::<Decimal>()?,
                unit_price_net: "5.56".parse::<Decimal>()?,
                unit_price_gross: "6.50".parse::<Decimal>()?,
                price_includes_vat: true,
                vat_rate: "17".parse::<Decimal>()?,
                ordered_at: ordered_at,
            })
            .await?,
        );
    }

    app.post("/api/receipts")
        .acting_as(&user)
        .json(json!({ "lines": [{ "item_id": bearing.id, "quantity": 2 }] }))
        .await
        .assert_created();

    let arrived: Vec<bool> = WorkOrderLine::query()
        .order_by(WorkOrderLine::id)
        .get()
        .await?
        .iter()
        .filter(|line| lines.iter().any(|ours| ours.id == line.id))
        .map(|line| line.arrived_at.is_some())
        .collect();
    assert_eq!(arrived, [true, false]);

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

/// The bodies the PHP version's validator gave, from `ReceiptRequest`'s rules (ideas/018).
#[laravel::test]
async fn words_the_receipt_errors_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let post = |data: Value| app.post("/api/receipts").acting_as(&user).json(data);
    let required = json!({
        "message": "Поље ставке је обавезно.",
        "errors": { "lines": ["Поље ставке је обавезно."] },
    });

    post(json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(required.clone());
    post(json!({ "lines": [] })).await.assert_exact_json(required);
    post(json!({
        "location_id": 999999,
        "supplier_id": 999999,
        "document_number": "d".repeat(51),
        "lines": [
            { "item_id": 0, "quantity": 0, "unit_cost": 1.234 },
            { "quantity": "abc", "unit_cost": -1 },
            { "item_id": 999999, "quantity": 1000001, "unit_cost": 100000000 },
        ],
    }))
    .await
    .assert_exact_json(json!({
        "message": "Одабрано поље локација није валидно. (и још 13 грешака)",
        "errors": {
            "location_id": ["Одабрано поље локација није валидно."],
            "supplier_id": ["Одабрано поље добављач није валидно."],
            "document_number": ["Поље број документа мора садржати мање од 50 карактера."],
            "lines.0.item_id": ["Одабрано поље артикал није валидно."],
            "lines.1.item_id": ["Поље артикал је обавезно."],
            "lines.2.item_id": ["Одабрано поље артикал није валидно."],
            "lines.0.quantity": ["Поље количина мора да буде већи од 0."],
            "lines.1.quantity": [
                "Поље количина мора бити број.",
                "Поље количина мора да буде већи од 0.",
                "Количина мора имати 0-3 децималних места.",
            ],
            "lines.2.quantity": ["Поље количина мора бити мање од 1000000."],
            "lines.0.unit_cost": ["Набавна цијена мора имати 0-2 децималних места."],
            "lines.1.unit_cost": ["Поље набавна цијена мора бити најмање 0."],
            "lines.2.unit_cost": ["Поље набавна цијена мора бити мање од 99999999.99."],
        },
    }));
    post(json!({ "lines": [{ "item_id": 999999, "quantity": 1.2345 }] }))
        .await
        .assert_exact_json(json!({
            "message": "Одабрано поље артикал није валидно. (и још 1 грешака)",
            "errors": {
                "lines.0.item_id": ["Одабрано поље артикал није валидно."],
                "lines.0.quantity": ["Количина мора имати 0-3 децималних места."],
            },
        }));

    let english = create!(User::factory() { language: Language::English }).await?;
    assign_role(&english, Role::FrontDesk).await?;
    app.post("/api/receipts")
        .acting_as(&english)
        .json(json!({ "location_id": 999999, "lines": [{ "item_id": 0, "quantity": 0, "unit_cost": 1.234 }] }))
        .await
        .assert_exact_json(json!({
            "message": "The selected location is invalid. (and 3 more errors)",
            "errors": {
                "location_id": ["The selected location is invalid."],
                "lines.0.item_id": ["The selected item is invalid."],
                "lines.0.quantity": ["The quantity field must be greater than 0."],
                "lines.0.unit_cost": ["The purchase price field must have 0-2 decimal places."],
            },
        }));

    Ok(())
}

#[laravel::test]
async fn adds_suppliers_refusing_a_name_taken_in_either_script(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let post = |name: &str| {
        app.post("/api/suppliers")
            .acting_as(&user)
            .json(json!({ "name": name, "phone": "065/111-222", "archived": true }))
    };

    let added = post("Алат-Промет д.о.о.").await;
    added
        .assert_created()
        .assert_json_path("data.phone", "065/111-222")
        .assert_json_path("data.archived", false);
    assert_described(&added, "suppliers.store");
    post("Alat-Promet d.o.o.")
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({
            "message": "Поље назив већ постоји.",
            "errors": { "name": ["Поље назив већ постоји."] },
        }));

    Ok(())
}

#[laravel::test]
async fn archives_a_supplier_and_lists_the_suppliers_by_name(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Manager).await?;
    let mut ids = Vec::new();
    for name in ["Техно Дијелови", "Алат-Промет д.о.о.", "Лежај Центар"] {
        ids.push(
            create!(Supplier {
                name,
                phone: "065/111-222"
            })
            .await?
            .id,
        );
    }
    let url = format!("/api/suppliers/{}", ids[0]);

    let archived = app
        .put(&url)
        .acting_as(&user)
        .json(json!({ "name": "Техно Дијелови", "archived": true }))
        .await;
    archived
        .assert_ok()
        .assert_json_path("data.archived", true)
        .assert_json_path("data.phone", "065/111-222");
    assert_described(&archived, "suppliers.update");
    app.put(&url)
        .acting_as(&user)
        .json(json!({ "name": "Техно Дијелови д.о.о." }))
        .await
        .assert_json_path("data.archived", true);

    let listed = app.get("/api/suppliers").acting_as(&user).await;
    listed.assert_ok();
    assert_described(&listed, "suppliers.index");
    assert_eq!(
        column(&listed, "/name"),
        [
            json!("Алат-Промет д.о.о."),
            json!("Лежај Центар"),
            json!("Техно Дијелови д.о.о.")
        ]
    );

    Ok(())
}

#[laravel::test]
async fn words_the_supplier_errors_as_the_php_version_did(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk).await?;
    let post = |data: Value| app.post("/api/suppliers").acting_as(&user).json(data);

    post(json!({})).await.assert_unprocessable().assert_exact_json(json!({
        "message": "Поље назив је обавезно.",
        "errors": { "name": ["Поље назив је обавезно."] },
    }));
    post(json!({
        "name": "n".repeat(256),
        "phone": "1".repeat(51),
        "email": "x",
        "notes": "n".repeat(2001),
    }))
    .await
    .assert_exact_json(json!({
        "message": "Поље назив мора садржати мање од 255 карактера. (и још 3 грешака)",
        "errors": {
            "name": ["Поље назив мора садржати мање од 255 карактера."],
            "phone": ["Поље телефон мора садржати мање од 50 карактера."],
            "email": ["Формат поља е-пошта није валидан."],
            "notes": ["Поље напомена мора садржати мање од 2000 карактера."],
        },
    }));

    Ok(())
}
