use laravel::model::update;
use serde::{Deserialize, Serialize};

use crate::models::core::Setting;
use crate::models::work::WorkOrder;

/// The "work_orders.numbering" setting (PHP log 009).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Numbering {
    pub prefix: String,
    pub yearly: bool,
    pub next: u64,
    pub year: i32,
}

/// The next work order number: `{prefix}{next}`, or `{prefix}{year}-{next:4}` restarting each year. Call it inside the
/// work order's transaction: the setting's row stays locked until that commits, so concurrent intakes can't take the
/// same number.
pub async fn next_work_order_number() -> laravel::Result<String> {
    let mut setting = Setting::query()
        .filter(Setting::key.eq("work_orders.numbering"))
        .lock_for_update()
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("the work_orders.numbering setting is missing"))?;
    let (number, numbering) = peek(serde_json::from_value(setting.value.clone())?).await?;

    update!(setting {
        value: serde_json::to_value(numbering)?
    })
    .await?;

    Ok(number)
}

/// The number the next intake gets, and the setting after taking it. Numbers already taken are skipped, so the next
/// number can be set to anything (PHP log 017).
pub async fn peek(mut numbering: Numbering) -> laravel::Result<(String, Numbering)> {
    let year = i32::from(laravel::now().year());
    if numbering.yearly && numbering.year != year {
        numbering.year = year;
        numbering.next = 1;
    }

    loop {
        let number = if numbering.yearly {
            format!("{}{year}-{:04}", numbering.prefix, numbering.next)
        } else {
            format!("{}{}", numbering.prefix, numbering.next)
        };
        numbering.next += 1;

        if !WorkOrder::query()
            .filter(WorkOrder::number.eq(&number))
            .exists()
            .await?
        {
            return Ok((number, numbering));
        }
    }
}
