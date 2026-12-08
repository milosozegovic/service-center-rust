use laravel::db::AnyTransaction;

use crate::support::schema::timestamptz;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("crm.assets", |table| {
            table.id();
            table.foreign_id("client_id").references("crm.clients");
            table.foreign_id("asset_type_id").references("crm.asset_types");
            table.string("brand").length(100).nullable();
            table.string("model").length(100).nullable();
            // serial number for tools, VIN for cars (PHP log 007)
            table.string("identifier").length(100).nullable();
            table.text("notes").nullable();
            table.jsonb("custom_fields").default("{}");
            table.text("search_text");
            table.timestamps();
            table.soft_deletes();

            table.index("client_id");
        })
        .await?;

    timestamptz(tx, "crm.assets", &["created_at", "updated_at", "deleted_at"]).await?;

    tx.schema()
        .create("crm.asset_owner_changes", |table| {
            table.id();
            table.foreign_id("asset_id").references("crm.assets");
            table.foreign_id("from_client_id").references("crm.clients");
            table.foreign_id("to_client_id").references("crm.clients");
            table.foreign_id("user_id").nullable().references("public.users").null_on_delete();
            table.timestamp("created_at");

            table.index("asset_id");
        })
        .await?;

    timestamptz(tx, "crm.asset_owner_changes", &["created_at"]).await
}
