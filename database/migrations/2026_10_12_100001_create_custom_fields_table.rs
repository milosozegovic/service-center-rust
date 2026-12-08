use laravel::db::AnyTransaction;

use crate::support::schema::timestamptz;

/// The business's own fields (PHP log 008); their values live in a jsonb column on each entity.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("core.custom_fields", |table| {
            table.id();
            table.string("entity").length(30);
            table.foreign_id("asset_type_id").nullable().references("crm.asset_types");
            table.string("key").length(50);
            table.string("label").length(100);
            table.string("type").length(20);
            table.jsonb("options").nullable();
            table.boolean("required").default(false);
            table.boolean("searchable").default(false);
            table.integer("position").default(0);
            table.timestamp("archived_at").nullable();
            table.timestamps();

            table.unique(["entity", "key"]);
        })
        .await?;

    timestamptz(tx, "core.custom_fields", &["archived_at", "created_at", "updated_at"]).await
}
