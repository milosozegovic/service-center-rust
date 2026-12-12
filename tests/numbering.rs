use app::actions::work::{Intake, create_work_order};
use app::models::core::Setting;
use app::models::crm::Asset;
use app::models::work::WorkOrder;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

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

async fn numbering(changes: Value) -> laravel::Result<()> {
    let mut setting = Setting::find_or_fail("work_orders.numbering".to_owned()).await?;
    let mut value = setting.value.clone();
    if let (Some(value), Some(changes)) = (value.as_object_mut(), changes.as_object()) {
        value.extend(changes.clone());
    }

    update!(setting { value: value }).await
}

#[laravel::test]
async fn counts_from_1_by_default(_app: Application) -> laravel::Result<()> {
    assert_eq!(work_order().await?.number, "1");
    assert_eq!(work_order().await?.number, "2");

    Ok(())
}

#[laravel::test]
async fn puts_the_prefix_before_the_counter(_app: Application) -> laravel::Result<()> {
    numbering(json!({ "prefix": "RN-", "next": 1042 })).await?;

    assert_eq!(work_order().await?.number, "RN-1042");
    assert_eq!(work_order().await?.number, "RN-1043");

    Ok(())
}

#[laravel::test]
async fn restarts_a_yearly_number_at_1_in_a_new_year(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-01-02T08:00:00Z".parse::<Timestamp>()?);
    numbering(json!({ "prefix": "RN-", "yearly": true, "next": 41, "year": 2025 })).await?;

    assert_eq!(work_order().await?.number, "RN-2026-0001");
    assert_eq!(work_order().await?.number, "RN-2026-0002");

    Ok(())
}

#[laravel::test]
async fn continues_a_yearly_number_within_the_year(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-10-14T08:00:00Z".parse::<Timestamp>()?);
    numbering(json!({ "yearly": true, "next": 7, "year": 2026 })).await?;

    assert_eq!(work_order().await?.number, "2026-0007");

    Ok(())
}

#[laravel::test]
async fn skips_numbers_already_taken(_app: Application) -> laravel::Result<()> {
    work_order().await?;
    work_order().await?;
    numbering(json!({ "next": 1 })).await?;

    assert_eq!(work_order().await?.number, "3");

    Ok(())
}
