use laravel::db::AnyTransaction;

use crate::support::schema::timestamptz;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // the business's own statuses, each mapped to a fixed stage (PHP log 008)
    tx.schema()
        .create("work.statuses", |table| {
            table.id();
            table.string("name").length(100);
            table.string("stage").length(30);
            table.string("color").length(20);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    timestamptz(tx, "work.statuses", &["created_at", "updated_at"]).await?;

    tx.schema()
        .create("work.orders", |table| {
            table.id();
            table.string("number").length(30).unique();
            table.foreign_id("location_id").references("core.locations");
            table.foreign_id("client_id").references("crm.clients");
            table.foreign_id("asset_id").references("crm.assets");
            table.foreign_id("status_id").references("work.statuses");
            table.timestamp("status_changed_at");
            table.foreign_id("assigned_to").nullable().references("public.users").null_on_delete();
            table.text("fault_description");
            table.text("visible_damage").nullable();
            table.text("notes").nullable();
            table.boolean("under_warranty").default(false);
            table.timestamp("client_approved_at").nullable();
            table.foreign_id("client_approved_by").nullable().references("public.users").null_on_delete();
            table.text("search_text");
            table.foreign_id("created_by").nullable().references("public.users").null_on_delete();
            table.timestamps();

            table.index("client_id");
            table.index("asset_id");
            table.index("status_id");
        })
        .await?;

    timestamptz(tx, "work.orders", &["status_changed_at", "client_approved_at", "created_at", "updated_at"]).await?;

    tx.schema()
        .create("work.order_accessories", |table| {
            table.id();
            table.foreign_id("order_id").references("work.orders").cascade_on_delete();
            table.string("description");
            table.string("serial_number").length(100).nullable();
            table.integer("position").default(0);

            table.index("order_id");
        })
        .await?;

    tx.schema()
        .create("work.order_status_changes", |table| {
            table.id();
            table.foreign_id("order_id").references("work.orders").cascade_on_delete();
            table.foreign_id("from_status_id").nullable().references("work.statuses");
            table.foreign_id("to_status_id").references("work.statuses");
            table.foreign_id("user_id").nullable().references("public.users").null_on_delete();
            table.timestamp("created_at");

            table.index("order_id");
        })
        .await?;

    timestamptz(tx, "work.order_status_changes", &["created_at"]).await
}
