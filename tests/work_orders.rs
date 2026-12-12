mod common;

use app::actions::work::{Intake, create_work_order};
use app::enums::core::{Language, Role};
use app::enums::inventory::MovementType;
use app::enums::work::{LineKind, WorkStage};
use app::models::User;
use app::models::core::Location;
use app::models::crm::{Asset, Client};
use app::models::inventory::{Item, StockLevel, StockMovement, Unit};
use app::models::work::{WorkOrder, WorkOrderLine, WorkOrderStatus};
use app::testing::assign_role;
use common::assert_described;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn signed_in(role: Role, language: Option<Language>) -> laravel::Result<User> {
    let user = create!(User::factory() { name: "Јована Јовић", language: language }).await?;
    assign_role(&user, role).await?;

    Ok(user)
}

async fn tool() -> laravel::Result<Asset> {
    Asset::factory().from_template().await?.create().await
}

/// The PHP tests' `workOrder()`: a tool taken in by the owner.
async fn work_order(fault: &str) -> laravel::Result<WorkOrder> {
    let asset = tool().await?;
    let owner = User::query()
        .filter(User::username.eq("admin"))
        .first()
        .await?
        .map(|owner| owner.id);

    create_work_order(
        Intake {
            client_id: asset.client_id,
            asset_id: asset.id,
            location_id: None,
            assigned_to: None,
            fault_description: fault.to_owned(),
            visible_damage: None,
            notes: None,
            under_warranty: false,
        },
        Vec::new(),
        owner,
    )
    .await
}

async fn status_in(stage: WorkStage) -> laravel::Result<WorkOrderStatus> {
    let status = WorkOrderStatus::query()
        .filter(WorkOrderStatus::stage.eq(stage) & WorkOrderStatus::archived_at.is_null())
        .order_by(WorkOrderStatus::position)
        .order_by(WorkOrderStatus::id)
        .first()
        .await?;

    Ok(status.expect("the installation's statuses"))
}

async fn main_location() -> laravel::Result<Location> {
    let location = Location::query()
        .filter(Location::archived_at.is_null())
        .order_by(Location::position)
        .order_by(Location::id)
        .first()
        .await?;

    Ok(location.expect("the installation's location"))
}

fn intake(asset: &Asset, more: Value) -> Value {
    let mut intake = json!({
        "client_id": asset.client_id,
        "asset_id": asset.id,
        "fault_description": "Варничи четкица, губи снагу",
    });
    if let (Some(intake), Some(more)) = (intake.as_object_mut(), more.as_object()) {
        intake.extend(more.clone());
    }

    intake
}

fn ids(response: &TestResponse) -> Vec<u64> {
    response.json()["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|order| order["id"].as_u64())
        .collect()
}

#[laravel::test]
async fn takes_a_tool_in_with_the_first_received_status_recorded_in_its_history(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let asset = tool().await?;

    let response = app
        .post("/api/work-orders")
        .acting_as(&user)
        .json(intake(
            &asset,
            json!({
                "visible_damage": "Огреботине на кућишту",
                "under_warranty": true,
                "accessories": [{ "description": "Кофер" }, { "description": "Батерија", "serial_number": "BL1850" }],
            }),
        ))
        .await;

    response
        .assert_created()
        .assert_json_path("data.status.stage", "received")
        .assert_json_path("data.location_id", main_location().await?.id)
        .assert_json_path("data.under_warranty", true)
        .assert_json_path("data.accessories.0.description", "Кофер")
        .assert_json_path("data.accessories.1.serial_number", "BL1850")
        .assert_json_count_at("data.status_changes", 1)
        .assert_json_path("data.status_changes.0.from", Value::Null)
        .assert_json_path("data.created_by", "Јована Јовић")
        .assert_json_path("data.lines", json!([]))
        .assert_json_path("data.diagnostic_fee", Value::Null)
        .assert_json_path("data.totals", json!({ "net": "0.00", "vat": "0.00", "gross": "0.00" }));
    assert_described(&response, "work-orders.store");

    Ok(())
}

/// The PHP version's bodies, word for word, except Latin's summary (ideas/013).
#[laravel::test]
async fn needs_a_client_one_of_the_clients_tools_and_the_fault(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;

    app.post("/api/work-orders")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_exact_json(json!({
            "message": "Поље клијент је обавезно. (и још 2 грешака)",
            "errors": {
                "client_id": ["Поље клијент је обавезно."],
                "asset_id": ["Поље алат је обавезно."],
                "fault_description": ["Поље опис квара је обавезно."],
            },
        }));

    app.post("/api/work-orders")
        .acting_as(&user)
        .json(json!({
            "client_id": 999999,
            "asset_id": 999999,
            "location_id": 999999,
            "assigned_to": 999999,
            "fault_description": "f".repeat(2001),
            "accessories": [{ "description": null }, { "description": "Kofer", "serial_number": "s".repeat(101) }],
        }))
        .await
        .assert_exact_json(json!({
            "message": "Одабрано поље клијент није валидно. (и још 6 грешака)",
            "errors": {
                "client_id": ["Одабрано поље клијент није валидно."],
                "asset_id": ["Одабрано поље алат није валидно."],
                "location_id": ["Одабрано поље локација није валидно."],
                "assigned_to": ["Одабрано поље сервисер није валидно."],
                "fault_description": ["Поље опис квара мора садржати мање од 2000 карактера."],
                "accessories.0.description": ["Поље опис прибора је обавезно."],
                "accessories.1.serial_number": ["Поље серијски број прибора мора садржати мање од 100 карактера."],
            },
        }));

    let english = signed_in(Role::FrontDesk, Some(Language::English)).await?;
    app.post("/api/work-orders")
        .acting_as(&english)
        .json(json!({}))
        .await
        .assert_json_path("message", "The client field is required. (and 2 more errors)");

    let someone_elses = tool().await?;
    let asset = tool().await?;
    app.post("/api/work-orders")
        .acting_as(&user)
        .json(intake(&asset, json!({ "asset_id": someone_elses.id })))
        .await
        .assert_unprocessable()
        .assert_invalid(&["asset_id"]);

    Ok(())
}

#[laravel::test]
async fn records_when_and_by_whom_the_client_approved(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let asset = tool().await?;

    let response = app
        .post("/api/work-orders")
        .acting_as(&user)
        .json(intake(&asset, json!({ "client_approved": true })))
        .await;

    response
        .assert_created()
        .assert_json_path_where("data.client_approved_at", |at: Option<String>| at.is_some())
        .assert_json_path("data.client_approved_by", "Јована Јовић");

    Ok(())
}

#[laravel::test]
async fn assigns_only_owners_managers_and_active_technicians(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let technician = signed_in(Role::Technician, None).await?;
    let front_desk = signed_in(Role::FrontDesk, None).await?;
    let mut gone = signed_in(Role::Technician, None).await?;
    update!(gone {
        deactivated_at: laravel::now()
    })
    .await?;
    let asset = tool().await?;

    app.post("/api/work-orders")
        .acting_as(&user)
        .json(intake(&asset, json!({ "assigned_to": technician.id })))
        .await
        .assert_created();
    for refused in [&front_desk, &gone] {
        app.post("/api/work-orders")
            .acting_as(&user)
            .json(intake(&asset, json!({ "assigned_to": refused.id })))
            .await
            .assert_invalid(&["assigned_to"]);
    }

    let assignees = app.get("/api/work-orders/assignees").acting_as(&user).await;
    assert_described(&assignees, "work-orders.assignees");
    let assignable = ids(&assignees);
    let owner = User::query()
        .filter(User::username.eq("admin"))
        .first()
        .await?
        .expect("the owner");
    assert!(assignable.contains(&technician.id) && assignable.contains(&owner.id));
    assert!(!assignable.contains(&front_desk.id) && !assignable.contains(&gone.id));

    Ok(())
}

#[laravel::test]
async fn wont_take_a_tool_in_at_an_archived_location(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let asset = tool().await?;
    let closed = create!(Location {
        name: "Друга",
        archived_at: Some(laravel::now().timestamp())
    })
    .await?;

    app.post("/api/work-orders")
        .acting_as(&user)
        .json(intake(&asset, json!({ "location_id": closed.id })))
        .await
        .assert_invalid(&["location_id"]);

    Ok(())
}

#[laravel::test]
async fn changes_the_status_and_records_each_change(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let order = work_order("Не ради").await?;
    let repairing = status_in(WorkStage::InProgress).await?;
    let url = format!("/api/work-orders/{}/status", order.id);

    let changed = app
        .post(&url)
        .acting_as(&user)
        .json(json!({ "status_id": repairing.id }))
        .await;
    changed
        .assert_ok()
        .assert_json_path("data.status.id", repairing.id)
        .assert_json_count_at("data.status_changes", 2)
        .assert_json_path("data.status_changes.0.user", "Јована Јовић");
    assert_described(&changed, "work-orders.status");

    // the same status again isn't a change
    app.post(&url)
        .acting_as(&user)
        .json(json!({ "status_id": repairing.id }))
        .await
        .assert_json_count_at("data.status_changes", 2);

    Ok(())
}

#[laravel::test]
async fn refuses_an_archived_status(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, Some(Language::SerbianLatin)).await?;
    let order = work_order("Не ради").await?;
    let mut old = status_in(WorkStage::InProgress).await?;
    update!(old {
        archived_at: laravel::now()
    })
    .await?;

    app.post(format!("/api/work-orders/{}/status", order.id))
        .acting_as(&user)
        .json(json!({ "status_id": old.id }))
        .await
        .assert_exact_json(json!({
            "message": "Odabrano polje status nije validno.",
            "errors": { "status_id": ["Odabrano polje status nije validno."] },
        }));

    Ok(())
}

#[laravel::test]
async fn updates_the_intake_data_replacing_the_accessories_and_clearing_the_technician(
    app: Application,
) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let owner = User::query()
        .filter(User::username.eq("admin"))
        .first()
        .await?
        .expect("the owner");
    let mut order = work_order("Не ради").await?;
    update!(order {
        assigned_to: Some(owner.id)
    })
    .await?;
    app::actions::work::save_accessories(
        order.id,
        vec![app::actions::work::Accessory {
            description: "Кофер".into(),
            serial_number: None,
        }],
    )
    .await?;
    let asset = Asset::find_or_fail(order.asset_id).await?;

    let response = app
        .put(format!("/api/work-orders/{}", order.id))
        .acting_as(&user)
        .json(intake(
            &asset,
            json!({
                "fault_description": "Не пали",
                "assigned_to": null,
                "notes": null,
                "accessories": [{ "description": "Пуњач", "serial_number": null }],
            }),
        ))
        .await;

    response
        .assert_ok()
        .assert_json_path("data.fault_description", "Не пали")
        .assert_json_path("data.assigned_to", Value::Null)
        .assert_json_path(
            "data.accessories",
            json!([{ "description": "Пуњач", "serial_number": null }]),
        );
    assert_described(&response, "work-orders.update");

    Ok(())
}

#[laravel::test]
async fn lists_open_work_orders_newest_first_and_finds_them(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let first = work_order("Прегријава се").await?;
    let second = work_order("Не ради").await?;
    let mut done = work_order("Не ради").await?;
    update!(done {
        status_id: status_in(WorkStage::PickedUp).await?.id
    })
    .await?;

    let open = app.get("/api/work-orders?open=1").acting_as(&user).await;
    assert_described(&open, "work-orders.index");
    assert_eq!(ids(&open), [second.id, first.id]);

    // the factory names clients at random; these are set so no other work order can match
    let mut client = Client::find_or_fail(second.client_id).await?;
    update!(client {
        name: "Јелена Јовановић"
    })
    .await?;
    let mut asset = Asset::find_or_fail(second.asset_id).await?;
    update!(asset {
        identifier: Some("SN-998877".to_owned())
    })
    .await?;

    for (search, found) in [
        ("pregrijava", first.id),
        ("jelena%20jovanovic", second.id),
        ("998877", second.id),
    ] {
        let response = app
            .get(format!("/api/work-orders?search={search}"))
            .acting_as(&user)
            .await;
        assert_eq!(ids(&response), [found], "{search}");
    }

    app.get(format!("/api/work-orders?asset_id={}", first.asset_id))
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 1);

    Ok(())
}

#[laravel::test]
async fn an_archived_client_stays_on_their_work_order(app: Application) -> laravel::Result<()> {
    let owner = signed_in(Role::Owner, None).await?;
    let order = work_order("Не ради").await?;

    app.delete(format!("/api/clients/{}", order.client_id))
        .acting_as(&owner)
        .await
        .assert_no_content();

    app.get(format!("/api/work-orders/{}", order.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_path("data.client.id", order.client_id);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_counts_open_work_orders_and_lists_the_waiting_ones(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let waiting = work_order("Чека лежај").await?;
    let mut ready = work_order("Готово").await?;
    update!(ready {
        status_id: status_in(WorkStage::Done).await?.id
    })
    .await?;
    let mut parts = work_order("Наручен прекидач").await?;
    update!(parts {
        status_id: status_in(WorkStage::InProgress).await?.id
    })
    .await?;
    let mut waiting_status = waiting.clone();
    update!(waiting_status {
        status_id: status_in(WorkStage::WaitingForParts).await?.id
    })
    .await?;
    let item = item().await?;
    create!(WorkOrderLine {
        order_id: parts.id,
        kind: LineKind::Part,
        item_id: Some(item.id),
        quantity: decimal("1"),
        unit_price_net: decimal("10.00"),
        unit_price_gross: decimal("11.70"),
        price_includes_vat: true,
        vat_rate: decimal("17"),
        ordered_at: Some(laravel::now().timestamp()),
        arrived_at: Some(laravel::now().timestamp()),
    })
    .await?;

    let response = app.get("/api/work-orders/summary").acting_as(&user).await;

    response
        .assert_ok()
        .assert_json_path("data.stages.received", 0)
        .assert_json_path("data.stages.in_progress", 1)
        .assert_json_path("data.stages.waiting_for_parts", 1)
        .assert_json_path("data.stages.done", 1)
        .assert_json_path("data.ready_for_pickup.0.id", ready.id)
        .assert_json_path("data.waiting_for_parts.0.id", parts.id)
        .assert_json_path("data.waiting_for_parts.0.ordered_parts.0.name", item.name.as_str())
        .assert_json_path("data.waiting_for_parts.1.id", waiting.id)
        .assert_json_missing_path("data.waiting_for_parts.0.lines");
    assert_described(&response, "work-orders.summary");

    Ok(())
}

#[laravel::test]
async fn parts_leave_stock_when_the_work_is_done_and_return_when_its_reopened(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::Technician, None).await?;
    let order = work_order("Мијења се прекидач").await?;
    let item = item().await?;
    create!(WorkOrderLine {
        order_id: order.id,
        kind: LineKind::Part,
        item_id: Some(item.id),
        quantity: decimal("2"),
        unit_price_net: decimal("5.56"),
        unit_price_gross: decimal("6.50"),
        price_includes_vat: true,
        vat_rate: decimal("17"),
    })
    .await?;
    let url = format!("/api/work-orders/{}/status", order.id);
    let stock = async || -> laravel::Result<Decimal> {
        let level = StockLevel::query()
            .filter(StockLevel::item_id.eq(item.id) & StockLevel::location_id.eq(order.location_id))
            .first()
            .await?;
        Ok(level.map(|level| level.quantity).unwrap_or_else(|| decimal("0")))
    };

    let done = app
        .post(&url)
        .acting_as(&user)
        .json(json!({ "status_id": status_in(WorkStage::Done).await?.id }))
        .await;
    done.assert_ok()
        .assert_json_path("data.lines.0.consumed", true)
        .assert_json_path("data.lines.0.total_gross", "13.00")
        .assert_json_path(
            "data.totals",
            json!({ "net": "11.11", "vat": "1.89", "gross": "13.00" }),
        );
    assert_eq!(stock().await?, decimal("-2"));

    app.post(&url)
        .acting_as(&user)
        .json(json!({ "status_id": status_in(WorkStage::InProgress).await?.id }))
        .await
        .assert_json_path("data.lines.0.consumed", false);
    assert_eq!(stock().await?, decimal("0"));

    let movements = StockMovement::query()
        .filter(StockMovement::order_id.eq(order.id))
        .order_by(StockMovement::id)
        .get()
        .await?;
    let ledger: Vec<(MovementType, String, String)> = movements
        .iter()
        .map(|movement| {
            (
                movement.r#type,
                movement.quantity.to_string(),
                movement.balance_after.to_string(),
            )
        })
        .collect();
    assert_eq!(
        ledger,
        [
            (MovementType::Consumption, "-2.000".to_owned(), "-2.000".to_owned()),
            (MovementType::Consumption, "2.000".to_owned(), "0.000".to_owned()),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn parts_taken_out_move_with_the_work_order_to_another_location(app: Application) -> laravel::Result<()> {
    let user = signed_in(Role::FrontDesk, None).await?;
    let mut order = work_order("Мијења се прекидач").await?;
    let item = item().await?;
    create!(WorkOrderLine {
        order_id: order.id,
        kind: LineKind::Part,
        item_id: Some(item.id),
        quantity: decimal("1"),
        unit_price_net: decimal("10.00"),
        unit_price_gross: decimal("11.70"),
        price_includes_vat: true,
        vat_rate: decimal("17"),
    })
    .await?;
    app::actions::work::change_work_order_status(&mut order, &status_in(WorkStage::Done).await?, None).await?;
    let first = order.location_id;
    let second = create!(Location {
        name: "Друга радња"
    })
    .await?;
    let asset = Asset::find_or_fail(order.asset_id).await?;

    app.put(format!("/api/work-orders/{}", order.id))
        .acting_as(&user)
        .json(intake(&asset, json!({ "location_id": second.id })))
        .await
        .assert_ok();

    let level = |location: u64| async move {
        StockLevel::query()
            .filter(StockLevel::item_id.eq(item.id) & StockLevel::location_id.eq(location))
            .first()
            .await
            .map(|level| level.map(|level| level.quantity.to_string()))
    };
    assert_eq!(level(first).await?.as_deref(), Some("0.000"));
    assert_eq!(level(second.id).await?.as_deref(), Some("-1.000"));

    Ok(())
}

fn decimal(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

async fn item() -> laravel::Result<Item> {
    let unit = Unit::query()
        .order_by(Unit::position)
        .first()
        .await?
        .expect("the installation's units");

    create!(Item {
        name: "Прекидач 230 V",
        unit_id: unit.id,
        part_number: "PN-1",
        search_text: "prekidac 230 v"
    })
    .await
}
