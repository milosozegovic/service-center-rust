use laravel::db::AnyTransaction;

use crate::support::schema::timestamptz;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("crm.clients", |table| {
            table.id();
            table.string("type").length(20);
            table.string("name");
            table.string("phone").length(50).nullable();
            table.string("email").nullable();
            table.string("address").nullable();
            table.string("postal_code").length(20).nullable();
            table.string("city").length(100).nullable();
            table.string("tax_number").length(13).nullable();
            table.string("vat_number").length(12).nullable();
            table.text("notes").nullable();
            // normalized name, email, numbers and city for search (support::search_text)
            table.text("search_text");
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    timestamptz(tx, "crm.clients", &["created_at", "updated_at", "deleted_at"]).await
}
