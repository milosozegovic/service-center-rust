use laravel::db::{self, col, seeder, values};
use laravel::model::{create, update};
use laravel::time::ToSpan;

use crate::actions::work::{Accessory, Intake, change_work_order_status, create_work_order};
use crate::models::User;
use crate::models::crm::{Asset, Client};
use crate::models::inventory::Item;
use crate::models::work::{WorkOrder, WorkOrderStatus, WorkOrderStatusChange};

/// Sample data for local development, never part of an installation's seed: `make demo`. Each part only runs while its
/// table is empty, so running it again adds nothing.
#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    if !Client::query().exists().await? {
        Client::factory().count(45).create().await?;
        Client::factory().company().count(15).create().await?;
        create!([
            Client::factory() { name: "Ђорђе Петровић", city: "Бања Лука", phone: "065/123-456" },
            Client::factory() { name: "Đorđe Čolić", city: "Bijeljina" },
        ])
        .await?;
    }

    if !Asset::query().exists().await? {
        let clients = Client::query().order_by(db::random()).limit(40).get().await?;

        for client in &clients {
            Asset::factory()
                .from_template()
                .await?
                .count(rand::random_range(1..=3))
                .for_(Asset::client, client)
                .create()
                .await?;
        }
    }

    if !WorkOrder::query().exists().await? {
        work_orders().await?;
    }

    // archived items count, so the codes 1001 to 1020 are given once
    if !Item::query().exists().await? {
        super::inventory_demo::inventory().await?;
    }

    Ok(())
}

const FAULTS: [&str; 12] = [
    "Ne radi, ne pali.",
    "Varniči kod četkica.",
    "Pregrijava se nakon par minuta.",
    "Slab udarac.",
    "Pukao prekidač.",
    "Ne drži bateriju.",
    "Čudan zvuk iz reduktora.",
    "Ne okreće se pod opterećenjem.",
    "Pušta ulje.",
    "Lanac ispada.",
    "Ne puni bateriju.",
    "Steže pa pusti.",
];

/// Work orders in every status, received up to two months ago, so the lists and the dashboard have something to show
/// (PHP's `DemoSeeder`).
async fn work_orders() -> laravel::Result<()> {
    let user = User::query().order_by(User::id).first().await?;
    let user_id = user.map(|user| user.id);
    let assignees = User::query().filter(User::assignable()).pluck(User::id).await?;
    let statuses = WorkOrderStatus::query()
        .order_by(WorkOrderStatus::position)
        .order_by(WorkOrderStatus::id)
        .get()
        .await?;
    let assets = Asset::query().order_by(db::random()).limit(30).get().await?;

    // received dates rise with the numbers, as they would in a real shop: the longest ago first
    let mut ages: Vec<(i64, i64)> = (0..assets.len())
        .map(|_| (rand::random_range(1..=60), rand::random_range(0..=600)))
        .collect();
    ages.sort_by(|a, b| b.cmp(a));
    let pick = |count: usize| (count > 0).then(|| rand::random_range(0..count));

    for (asset, (days_ago, minutes_ago)) in assets.iter().zip(ages) {
        let accessories = if rand::random_bool(0.4) {
            vec![
                Accessory {
                    description: "Baterija 18V".to_owned(),
                    serial_number: Some(format!("B{:06}", rand::random_range(0..1_000_000))),
                },
                Accessory {
                    description: "Kofer".to_owned(),
                    serial_number: None,
                },
            ]
        } else {
            Vec::new()
        };
        let intake = Intake {
            client_id: asset.client_id,
            asset_id: asset.id,
            location_id: None,
            assigned_to: rand::random_bool(0.7)
                .then(|| pick(assignees.len()).map(|index| assignees[index]))
                .flatten(),
            fault_description: FAULTS[rand::random_range(0..FAULTS.len())].to_owned(),
            visible_damage: None,
            notes: None,
            under_warranty: rand::random_bool(0.2),
        };
        let status = pick(statuses.len()).map(|index| &statuses[index]);
        let changed_days = rand::random_range(0..=days_ago.min(20));
        let mut order = create_work_order(intake, accessories, user_id).await?;
        if let Some(status) = status {
            change_work_order_status(&mut order, status, user_id).await?;
        }

        let received_at = laravel::now()
            .saturating_sub(days_ago.days())
            .saturating_sub(minutes_ago.minutes());
        let changed = received_at.saturating_add(changed_days.days());
        let (received_at, changed) = (received_at.timestamp(), changed.timestamp());
        update!(order {
            created_at: received_at,
            updated_at: changed,
            status_changed_at: changed
        })
        .quietly()
        .await?;

        let history = WorkOrderStatusChange::query()
            .filter(WorkOrderStatusChange::order_id.eq(order.id))
            .order_by(WorkOrderStatusChange::id)
            .pluck(WorkOrderStatusChange::id)
            .await?;
        for (index, id) in history.iter().enumerate() {
            let at = if index == 0 { received_at } else { changed };
            db::table("work.order_status_changes")
                .filter(col("id").eq(*id))
                .update(values! { created_at: at })
                .await?;
        }
    }

    Ok(())
}
