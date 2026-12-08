use laravel::db::AnyTransaction;

use crate::support::schema::timestamptz;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("crm.asset_types", |table| {
            table.id();
            table.string("name").length(100);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    timestamptz(tx, "crm.asset_types", &["created_at", "updated_at"]).await
}
