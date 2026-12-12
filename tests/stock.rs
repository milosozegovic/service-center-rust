use app::actions::inventory::{Delivery, Line, receive_stock};
use app::actions::work::{Intake, create_work_order};
use app::enums::core::Role;
use app::enums::work::WorkStage;
use app::models::User;
use app::models::core::Location;
use app::models::crm::Asset;
use app::models::inventory::{Item, StockLevel, Unit};
use app::models::work::{WorkOrder, WorkOrderStatus};
use app::testing::assign_role;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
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

async fn second_location() -> laravel::Result<Location> {
    create!(Location {
        name: "Друга локација",
        position: 1
    })
    .await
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

/// An item with `stock` received at the main location.
async fn item(name: &str, stock: &str) -> laravel::Result<Item> {
    let unit = Unit::query()
        .order_by(Unit::position)
        .order_by(Unit::id)
        .first_or_fail()
        .await?;
    let item = create!(Item {
        name,
        unit_id: unit.id,
        part_number: format!("PN-{name}"),
    })
    .await?;
    if stock != "0" {
        receive_stock(
            Delivery {
                location_id: main_location().await?.id,
                supplier_id: None,
                document_number: None,
                notes: None,
            },
            vec![Line {
                item_id: item.id,
                quantity: stock.parse()?,
                unit_cost: None,
            }],
            None,
        )
        .await?;
    }

    Ok(item)
}

async fn stock_of(item: &Item, location: &Location) -> laravel::Result<String> {
    let level = StockLevel::query()
        .filter(StockLevel::item_id.eq(item.id) & StockLevel::location_id.eq(location.id))
        .first()
        .await?;

    Ok(level
        .map(|level| level.quantity.with_scale(3).to_string())
        .unwrap_or_else(|| "0.000".to_owned()))
}

struct Shop<'a> {
    app: &'a Application,
    user: User,
}

impl Shop<'_> {
    async fn add_part(&self, order: &WorkOrder, item: &Item, quantity: &str, more: Value) -> TestResponse {
        let mut part = json!({
            "kind": "part",
            "item_id": item.id,
            "quantity": quantity,
            "price": 10,
            "price_includes_vat": true,
        });
        part.as_object_mut()
            .expect("an object")
            .extend(more.as_object().cloned().unwrap_or_default());

        let response = self
            .app
            .post(format!("/api/work-orders/{}/lines", order.id))
            .acting_as(&self.user)
            .json(part)
            .await;
        response.assert_ok();

        response
    }

    async fn move_to(&self, order: &WorkOrder, stage: WorkStage) -> laravel::Result<TestResponse> {
        let status = WorkOrderStatus::query()
            .filter(WorkOrderStatus::stage.eq(stage) & WorkOrderStatus::archived_at.is_null())
            .order_by(WorkOrderStatus::position)
            .order_by(WorkOrderStatus::id)
            .first_or_fail()
            .await?;

        let response = self
            .app
            .post(format!("/api/work-orders/{}/status", order.id))
            .acting_as(&self.user)
            .json(json!({ "status_id": status.id }))
            .await;
        response.assert_ok();

        Ok(response)
    }

    async fn levels(&self, item: &Item) -> Value {
        self.app
            .get(format!("/api/items/{}", item.id))
            .acting_as(&self.user)
            .await
            .json()["data"]["stock_levels"][0]
            .clone()
    }

    async fn receive(&self, item: &Item, quantity: &str, location: &Location) {
        self.app
            .post("/api/receipts")
            .acting_as(&self.user)
            .json(json!({ "location_id": location.id, "lines": [{ "item_id": item.id, "quantity": quantity }] }))
            .await
            .assert_created();
    }

    async fn line_of(&self, order: &WorkOrder) -> Value {
        self.app
            .get(format!("/api/work-orders/{}", order.id))
            .acting_as(&self.user)
            .await
            .json()["data"]["lines"][0]
            .clone()
    }
}

async fn shop(app: &Application) -> laravel::Result<Shop<'_>> {
    Ok(Shop {
        app,
        user: signed_in(Role::FrontDesk).await?,
    })
}

#[laravel::test]
async fn reserves_a_part_while_the_work_order_is_open(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let order = work_order().await?;
    let bearing = item("Лежај 6201-2RS", "10").await?;

    shop.add_part(&order, &bearing, "4", json!({})).await;

    let levels = shop.levels(&bearing).await;
    assert_eq!(
        [&levels["quantity"], &levels["reserved"], &levels["available"]],
        [&json!("10.000"), &json!("4.000"), &json!("6.000")]
    );
    app.get(format!("/api/items/{}", bearing.id))
        .acting_as(&shop.user)
        .await
        .assert_json_path("data.reserved_by.0.order_id", order.id)
        .assert_json_path("data.reserved_by.0.number", order.number.as_str())
        .assert_json_path("data.reserved_by.0.quantity", "4.000");
    let listed = app.get("/api/items").acting_as(&shop.user).await.json();
    let row = listed["data"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| row["id"] == json!(bearing.id))
        .cloned()
        .unwrap_or_default();
    assert_eq!(row["reserved"], json!("4.000"));

    Ok(())
}

#[laravel::test]
async fn takes_parts_out_of_stock_when_the_work_order_is_done_linked_to_it(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let order = work_order().await?;
    let bearing = item("Лежај 6201-2RS", "10").await?;
    shop.add_part(&order, &bearing, "4", json!({})).await;

    shop.move_to(&order, WorkStage::Done)
        .await?
        .assert_json_path("data.lines.0.consumed", true);

    assert_eq!(stock_of(&bearing, &main_location().await?).await?, "6.000");
    assert_eq!(shop.levels(&bearing).await["reserved"], json!("0.000"));
    app.get(format!("/api/items/{}/movements", bearing.id))
        .acting_as(&shop.user)
        .await
        .assert_json_path("data.0.type", "consumption")
        .assert_json_path("data.0.quantity", "-4.000")
        .assert_json_path("data.0.balance_after", "6.000")
        .assert_json_path("data.0.order", json!({ "id": order.id, "number": order.number }));

    Ok(())
}

#[laravel::test]
async fn keeps_them_out_when_the_tool_is_picked_up(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let order = work_order().await?;
    let bearing = item("Лежај 6201-2RS", "10").await?;
    shop.add_part(&order, &bearing, "4", json!({})).await;

    shop.move_to(&order, WorkStage::Done).await?;
    shop.move_to(&order, WorkStage::PickedUp).await?;

    assert_eq!(stock_of(&bearing, &main_location().await?).await?, "6.000");
    app.get(format!("/api/items/{}/movements", bearing.id))
        .acting_as(&shop.user)
        .await
        .assert_json_count_at("data", 2);

    Ok(())
}

#[laravel::test]
async fn puts_parts_back_when_a_done_work_order_is_reopened_or_cancelled(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;

    for (stage, reserved) in [(WorkStage::InProgress, "4.000"), (WorkStage::Cancelled, "0.000")] {
        let order = work_order().await?;
        let bearing = item(&format!("Лежај {stage:?}"), "10").await?;
        shop.add_part(&order, &bearing, "4", json!({})).await;

        shop.move_to(&order, WorkStage::Done).await?;
        shop.move_to(&order, stage).await?;

        assert_eq!(
            stock_of(&bearing, &main_location().await?).await?,
            "10.000",
            "{stage:?}"
        );
        assert_eq!(shop.levels(&bearing).await["reserved"], json!(reserved), "{stage:?}");
    }

    Ok(())
}

#[laravel::test]
async fn follows_a_quantity_changed_after_the_work_order_is_done(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let order = work_order().await?;
    let bearing = item("Лежај 6201-2RS", "10").await?;
    let line = shop.add_part(&order, &bearing, "4", json!({})).await.json()["data"]["lines"][0]["id"].clone();
    shop.move_to(&order, WorkStage::Done).await?;
    let url = format!("/api/work-orders/{}/lines/{line}", order.id);
    let main = main_location().await?;

    for (quantity, stock) in [(json!(5), "5.000"), (json!(1.5), "8.500")] {
        app.put(&url)
            .acting_as(&shop.user)
            .json(json!({ "quantity": quantity, "price": 10, "price_includes_vat": true }))
            .await
            .assert_ok();

        assert_eq!(stock_of(&bearing, &main).await?, stock);
    }

    Ok(())
}

#[laravel::test]
async fn takes_a_part_added_to_a_done_work_order_at_once_and_puts_it_back_when_its_removed(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let order = work_order().await?;
    let bearing = item("Лежај 6201-2RS", "10").await?;
    let main = main_location().await?;
    shop.move_to(&order, WorkStage::Done).await?;

    let line = shop.add_part(&order, &bearing, "3", json!({})).await.json()["data"]["lines"][0]["id"].clone();
    assert_eq!(stock_of(&bearing, &main).await?, "7.000");

    app.delete(format!("/api/work-orders/{}/lines/{line}", order.id))
        .acting_as(&shop.user)
        .await
        .assert_ok()
        .assert_json_count_at("data.lines", 0);
    assert_eq!(stock_of(&bearing, &main).await?, "10.000");

    Ok(())
}

#[laravel::test]
async fn moves_used_parts_with_the_work_order_to_another_location(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let order = work_order().await?;
    let bearing = item("Лежај 6201-2RS", "10").await?;
    let branch = second_location().await?;
    shop.add_part(&order, &bearing, "4", json!({})).await;
    shop.move_to(&order, WorkStage::Done).await?;

    app.put(format!("/api/work-orders/{}", order.id))
        .acting_as(&shop.user)
        .json(json!({
            "client_id": order.client_id,
            "asset_id": order.asset_id,
            "fault_description": order.fault_description,
            "location_id": branch.id,
        }))
        .await
        .assert_ok();

    assert_eq!(stock_of(&bearing, &main_location().await?).await?, "10.000");
    assert_eq!(stock_of(&bearing, &branch).await?, "-4.000");

    Ok(())
}

#[laravel::test]
async fn lets_stock_go_below_zero(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let order = work_order().await?;
    let empty = item("Лежај", "0").await?;

    shop.add_part(&order, &empty, "2", json!({})).await;
    shop.move_to(&order, WorkStage::Done).await?;

    assert_eq!(stock_of(&empty, &main_location().await?).await?, "-2.000");

    Ok(())
}

#[laravel::test]
async fn marks_a_part_ordered_with_the_date_it_should_arrive(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let switch = item("Прекидач TG-73", "0").await?;

    let line = shop
        .add_part(
            &work_order().await?,
            &switch,
            "1",
            json!({ "ordered": true, "expected_on": "2026-10-20" }),
        )
        .await
        .json()["data"]["lines"][0]
        .clone();

    assert_ne!(line["ordered_at"], Value::Null);
    assert_eq!(line["expected_on"], json!("2026-10-20"));
    assert_eq!(line["arrived_at"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn marks_ordered_parts_arrived_when_the_item_is_received_oldest_first(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let switch = item("Прекидач TG-73", "0").await?;
    let main = main_location().await?;
    let first = work_order().await?;
    shop.add_part(&first, &switch, "2", json!({ "ordered": true })).await;
    app.travel(1.minutes());
    let second = work_order().await?;
    shop.add_part(&second, &switch, "3", json!({ "ordered": true })).await;

    shop.receive(&switch, "4", &main).await;
    assert_ne!(shop.line_of(&first).await["arrived_at"], Value::Null);
    assert_eq!(shop.line_of(&second).await["arrived_at"], Value::Null);

    shop.receive(&switch, "3", &main).await;
    assert_ne!(shop.line_of(&second).await["arrived_at"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn ignores_goods_received_at_another_location(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let switch = item("Прекидач TG-73", "0").await?;
    let order = work_order().await?;
    shop.add_part(&order, &switch, "1", json!({ "ordered": true })).await;

    shop.receive(&switch, "5", &second_location().await?).await;

    assert_eq!(shop.line_of(&order).await["arrived_at"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn clears_the_marker_and_its_dates(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let switch = item("Прекидач TG-73", "0").await?;
    let order = work_order().await?;
    let line = shop
        .add_part(
            &order,
            &switch,
            "1",
            json!({ "ordered": true, "expected_on": "2026-10-20" }),
        )
        .await
        .json()["data"]["lines"][0]["id"]
        .clone();
    shop.receive(&switch, "1", &main_location().await?).await;

    let line = app
        .put(format!("/api/work-orders/{}/lines/{line}", order.id))
        .acting_as(&shop.user)
        .json(json!({
            "quantity": 1,
            "price": 10,
            "price_includes_vat": true,
            "ordered": false,
            "expected_on": "2026-10-20",
        }))
        .await
        .json()["data"]["lines"][0]
        .clone();

    assert_eq!(
        [&line["ordered_at"], &line["expected_on"], &line["arrived_at"]],
        [&Value::Null, &Value::Null, &Value::Null]
    );

    Ok(())
}

#[laravel::test]
async fn keeps_the_date_a_part_was_first_ordered(app: Application) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let switch = item("Прекидач TG-73", "0").await?;
    let order = work_order().await?;
    let added = shop
        .add_part(&order, &switch, "1", json!({ "ordered": true }))
        .await
        .json();
    let (line, ordered_at) = (
        added["data"]["lines"][0]["id"].clone(),
        added["data"]["lines"][0]["ordered_at"].clone(),
    );
    app.travel(2.days());

    app.put(format!("/api/work-orders/{}/lines/{line}", order.id))
        .acting_as(&shop.user)
        .json(json!({ "quantity": 2, "price": 10, "ordered": true, "expected_on": "2026-12-20" }))
        .await
        .assert_json_path("data.lines.0.ordered_at", ordered_at)
        .assert_json_path("data.lines.0.expected_on", "2026-12-20");

    Ok(())
}

#[laravel::test]
async fn lists_waiting_work_orders_on_the_dashboard_arrived_parts_first_then_overdue_then_the_longest_waiting(
    app: Application,
) -> laravel::Result<()> {
    let shop = shop(&app).await?;
    let switch = item("Прекидач TG-73", "0").await?;
    let at = |time: &str| time.parse::<Timestamp>();

    app.travel_to(at("2026-10-01T08:00:00Z")?);
    let first = work_order().await?;
    shop.add_part(
        &first,
        &switch,
        "1",
        json!({ "ordered": true, "expected_on": "2026-10-30" }),
    )
    .await;
    app.travel_to(at("2026-10-02T08:00:00Z")?);
    let overdue = work_order().await?;
    shop.add_part(
        &overdue,
        &switch,
        "1",
        json!({ "ordered": true, "expected_on": "2026-10-05" }),
    )
    .await;
    app.travel_to(at("2026-10-03T08:00:00Z")?);
    let later = work_order().await?;
    shop.add_part(&later, &switch, "1", json!({ "ordered": true })).await;
    app.travel_to(at("2026-10-04T08:00:00Z")?);
    let no_parts_yet = work_order().await?;
    shop.move_to(&no_parts_yet, WorkStage::WaitingForParts).await?;

    // covers the oldest order's part only
    app.travel_to(at("2026-10-14T08:00:00Z")?);
    shop.receive(&switch, "1", &main_location().await?).await;

    let summary = app.get("/api/work-orders/summary").acting_as(&shop.user).await.json();
    let waiting = &summary["data"]["waiting_for_parts"];
    let ids: Vec<Value> = waiting
        .as_array()
        .into_iter()
        .flatten()
        .map(|order| order["id"].clone())
        .collect();
    assert_eq!(
        ids,
        [
            json!(first.id),
            json!(overdue.id),
            json!(later.id),
            json!(no_parts_yet.id)
        ]
    );
    assert_ne!(waiting[0]["ordered_parts"][0]["arrived_at"], Value::Null);

    Ok(())
}
