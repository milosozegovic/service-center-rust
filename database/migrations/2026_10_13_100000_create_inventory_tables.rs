use laravel::db::AnyTransaction;

use crate::support::schema::timestamptz;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("inventory.units", |table| {
            table.id();
            table.string("name").length(20);
            table.integer("position").default(0);
            table.timestamps();
        })
        .await?;

    timestamptz(tx, "inventory.units", &["created_at", "updated_at"]).await?;

    tx.schema()
        .create("inventory.categories", |table| {
            table.id();
            table.string("name").length(100);
            table.timestamps();
        })
        .await?;

    timestamptz(tx, "inventory.categories", &["created_at", "updated_at"]).await?;

    tx.schema()
        .create("inventory.suppliers", |table| {
            table.id();
            table.string("name");
            table.string("phone").length(50).nullable();
            table.string("email").nullable();
            table.text("notes").nullable();
            table.timestamp("archived_at").nullable();
            table.timestamps();
        })
        .await?;

    timestamptz(tx, "inventory.suppliers", &["archived_at", "created_at", "updated_at"]).await?;

    tx.schema()
        .create("inventory.items", |table| {
            table.id();
            table.string("name");
            table.foreign_id("unit_id").references("inventory.units");
            table.foreign_id("category_id").nullable().references("inventory.categories");
            table.string("manufacturer").length(100).nullable();
            table.string("part_number").length(100);
            // the part number without case, spaces, dots or dashes, for the duplicate warning (PHP log 018)
            table.string("part_number_key").length(100).nullable();
            table.string("sku").length(50).nullable();
            table.string("barcode").length(50).nullable();
            table.string("compatible_models").length(500).nullable();
            // both amounts, and which one was typed (PHP log 006)
            table.decimal("price_net", 12, 2).nullable();
            table.decimal("price_gross", 12, 2).nullable();
            table.boolean("price_includes_vat").nullable();
            table.text("notes").nullable();
            table.text("search_text");
            table.timestamps();
            table.soft_deletes();

            table.index("part_number_key");
            table.index("category_id");
        })
        .await?;

    timestamptz(tx, "inventory.items", &["created_at", "updated_at", "deleted_at"]).await?;

    tx.query("CREATE UNIQUE INDEX inventory_items_sku_unique ON inventory.items (lower(sku)) WHERE deleted_at IS NULL")
        .statement()
        .await?;

    tx.schema()
        .create("inventory.receipts", |table| {
            table.id();
            table.foreign_id("location_id").references("core.locations");
            table.foreign_id("supplier_id").nullable().references("inventory.suppliers");
            // the supplier's invoice or delivery note
            table.string("document_number").length(50).nullable();
            table.text("notes").nullable();
            table.foreign_id("user_id").nullable().references("public.users").null_on_delete();
            table.timestamp("created_at");

            table.index("supplier_id");
        })
        .await?;

    timestamptz(tx, "inventory.receipts", &["created_at"]).await?;

    // the ledger: append-only, the source of truth for stock (PHP log 003)
    tx.schema()
        .create("inventory.stock_movements", |table| {
            table.id();
            table.foreign_id("item_id").references("inventory.items");
            table.foreign_id("location_id").references("core.locations");
            table.string("type").length(20);
            table.decimal("quantity", 14, 3);
            table.decimal("balance_after", 14, 3);
            table.decimal("unit_cost", 12, 2).nullable();
            table.foreign_id("receipt_id").nullable().references("inventory.receipts");
            table.string("reason").length(20).nullable();
            table.text("note").nullable();
            table.foreign_id("user_id").nullable().references("public.users").null_on_delete();
            table.timestamp("created_at");

            table.index(["item_id", "id"]);
            table.index("receipt_id");
        })
        .await?;

    timestamptz(tx, "inventory.stock_movements", &["created_at"]).await?;

    // the balance the movements add up to, kept in the same transaction
    tx.schema()
        .create("inventory.stock_levels", |table| {
            table.foreign_id("item_id").references("inventory.items");
            table.foreign_id("location_id").references("core.locations");
            table.decimal("quantity", 14, 3).default("0");
            table.timestamp("updated_at").nullable();

            table.primary(["item_id", "location_id"]).name("stock_levels_pkey");
        })
        .await?;

    timestamptz(tx, "inventory.stock_levels", &["updated_at"]).await
}
