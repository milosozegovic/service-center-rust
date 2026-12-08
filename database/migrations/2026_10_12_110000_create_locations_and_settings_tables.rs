use laravel::db::{self, AnyTransaction, values};
use serde_json::json;

use crate::support::schema::timestamptz;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // a business's branches; work orders and stock belong to one (PHP log 005)
    tx.schema()
        .create("core.locations", |table| {
            table.id();
            table.string("name").length(100);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    timestamptz(tx, "core.locations", &["created_at", "updated_at"]).await?;

    tx.schema()
        .create("core.settings", |table| {
            table.string("key").length(100).primary();
            table.jsonb("value");
            table.timestamps();
        })
        .await?;

    timestamptz(tx, "core.settings", &["created_at", "updated_at"]).await?;

    // exists from the start, so taking a number can always lock this row
    let now = laravel::now();
    db::table("core.settings")
        .insert(values! {
            key: "work_orders.numbering",
            value: json!({ "prefix": "", "yearly": false, "next": 1, "year": now.year() }),
            created_at: &now,
            updated_at: &now,
        })
        .await?;

    Ok(())
}
