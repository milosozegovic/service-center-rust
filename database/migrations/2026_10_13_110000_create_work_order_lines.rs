use laravel::db::AnyTransaction;

use crate::support::schema::timestamptz;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("work.order_lines", |table| {
            table.id();
            table.foreign_id("order_id").references("work.orders").cascade_on_delete();
            table.string("kind").length(10);
            table.foreign_id("item_id").nullable().references("inventory.items");
            table.string("description").length(500).nullable();
            table.decimal("quantity", 14, 3);
            // both amounts, which one was typed, and the rate they were calculated with (PHP log 006)
            table.decimal("unit_price_net", 12, 2);
            table.decimal("unit_price_gross", 12, 2);
            table.boolean("price_includes_vat");
            table.decimal("vat_rate", 5, 2);
            table.timestamp("ordered_at").nullable();
            table.date("expected_on").nullable();
            table.timestamp("arrived_at").nullable();
            // what's out of stock for this line now, and where (PHP log 019)
            table.decimal("consumed_quantity", 14, 3).default("0");
            table.foreign_id("consumed_location_id").nullable().references("core.locations");
            table.integer("position").default(0);
            table.foreign_id("created_by").nullable().references("public.users").null_on_delete();
            table.timestamps();

            table.index("order_id");
            table.index("item_id");
        })
        .await?;

    timestamptz(tx, "work.order_lines", &["ordered_at", "arrived_at", "created_at", "updated_at"]).await?;

    // the fee copied from the setting at intake, and the shop's choice: null is automatic (PHP log 019)
    tx.schema()
        .alter("work.orders", |table| {
            table.decimal("diagnostic_fee_net", 12, 2).nullable();
            table.decimal("diagnostic_fee_gross", 12, 2).nullable();
            table.boolean("diagnostic_fee_includes_vat").nullable();
            table.decimal("diagnostic_fee_vat_rate", 5, 2).nullable();
            table.boolean("diagnostic_fee_applies").nullable();
        })
        .await?;

    tx.schema()
        .alter("inventory.stock_movements", |table| {
            table.foreign_id("order_id").nullable().references("work.orders");

            table.index("order_id");
        })
        .await
}
