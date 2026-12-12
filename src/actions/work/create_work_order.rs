use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;

use super::next_work_order_number;
use crate::enums::work::WorkStage;
use crate::models::core::{Location, Setting};
use crate::models::work::{WorkOrder, WorkOrderAccessory, WorkOrderStatus, WorkOrderStatusChange};
use crate::support::money;

/// What intake fills in; the rest is the action's.
pub struct Intake {
    pub client_id: u64,
    pub asset_id: u64,
    /// The first active location when unset.
    pub location_id: Option<u64>,
    pub assigned_to: Option<u64>,
    pub fault_description: String,
    pub visible_damage: Option<String>,
    pub notes: Option<String>,
    pub under_warranty: bool,
}

pub struct Accessory {
    pub description: String,
    pub serial_number: Option<String>,
}

/// Intake: numbers the work order, gives it the first "received" status and records that as its first status change.
/// The diagnostic fee is copied from the setting (PHP log 019).
pub async fn create_work_order(
    intake: Intake,
    accessories: Vec<Accessory>,
    user_id: Option<u64>,
) -> laravel::Result<WorkOrder> {
    db::transaction(async |_| {
        let status = WorkOrderStatus::query()
            .filter(WorkOrderStatus::stage.eq(WorkStage::Received) & WorkOrderStatus::archived_at.is_null())
            .order_by(WorkOrderStatus::position)
            .order_by(WorkOrderStatus::id)
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("no active status in the received stage"))?;
        let location_id = match intake.location_id {
            Some(id) => id,
            None => first_location().await?,
        };
        let fee = diagnostic_fee().await?;

        let order = create!(WorkOrder {
            number: next_work_order_number().await?,
            location_id: location_id,
            client_id: intake.client_id,
            asset_id: intake.asset_id,
            status_id: status.id,
            status_changed_at: laravel::now(),
            assigned_to: intake.assigned_to,
            fault_description: intake.fault_description,
            visible_damage: intake.visible_damage,
            notes: intake.notes,
            under_warranty: intake.under_warranty,
            created_by: user_id,
            diagnostic_fee_net: fee.as_ref().map(|fee| fee.net.clone()),
            diagnostic_fee_gross: fee.as_ref().map(|fee| fee.gross.clone()),
            diagnostic_fee_includes_vat: fee.as_ref().map(|fee| fee.includes_vat),
            diagnostic_fee_vat_rate: fee.as_ref().map(|fee| fee.rate.clone()),
        })
        .await?;

        create!(WorkOrderStatusChange {
            order_id: order.id,
            from_status_id: None::<u64>,
            to_status_id: status.id,
            user_id: user_id,
        })
        .await?;
        save_accessories(order.id, accessories).await?;

        Ok(order)
    })
    .await
}

/// The accessories in their order, after any the work order had.
pub async fn save_accessories(order_id: u64, accessories: Vec<Accessory>) -> laravel::Result<()> {
    for (position, accessory) in accessories.into_iter().enumerate() {
        create!(WorkOrderAccessory {
            order_id: order_id,
            description: accessory.description,
            serial_number: accessory.serial_number,
            position: position as i32,
        })
        .await?;
    }

    Ok(())
}

async fn first_location() -> laravel::Result<u64> {
    Location::query()
        .filter(Location::archived_at.is_null())
        .order_by(Location::position)
        .order_by(Location::id)
        .value(Location::id)
        .await?
        .ok_or_else(|| laravel::Error::msg("no active location"))
}

/// The diagnostic fee as a work order copies it: both amounts, which one was typed, and today's rate.
pub struct Fee {
    pub net: Decimal,
    pub gross: Decimal,
    pub includes_vat: bool,
    pub rate: Decimal,
}

/// The fee from the setting, while it's on (PHP log 019).
pub async fn diagnostic_fee() -> laravel::Result<Option<Fee>> {
    let setting = Setting::read("work_orders.diagnostic_fee").await?;
    let price = setting
        .get("price")
        .filter(|price| !price.is_null())
        .and_then(|price| price.to_string().trim_matches('"').parse::<Decimal>().ok());
    let (Some(true), Some(price)) = (setting.get("enabled").and_then(|enabled| enabled.as_bool()), price) else {
        return Ok(None);
    };

    let includes_vat = setting
        .get("price_includes_vat")
        .and_then(|includes| includes.as_bool())
        .unwrap_or(true);
    let rate = money::vat_rate().await?;
    let (net, gross) = money::amounts(&price, includes_vat, &rate);

    Ok(Some(Fee {
        net,
        gross,
        includes_vat,
        rate,
    }))
}
