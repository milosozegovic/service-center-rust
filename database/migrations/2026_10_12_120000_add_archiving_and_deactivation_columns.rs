use laravel::db::AnyTransaction;

use crate::support::schema::timestamptz;

/// Archived: not offered for new data, while what already points to it keeps it (PHP log 017).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("core.locations", |table| {
            table.string("address").nullable();
            table.string("phone").length(50).nullable();
            table.timestamp("archived_at").nullable();
        })
        .await?;

    timestamptz(tx, "core.locations", &["archived_at"]).await?;

    for archivable in ["work.statuses", "crm.asset_types"] {
        tx.schema()
            .alter(archivable, |table| {
                table.timestamp("archived_at").nullable();
            })
            .await?;

        timestamptz(tx, archivable, &["archived_at"]).await?;
    }

    tx.schema()
        .alter("users", |table| {
            table.timestamp("deactivated_at").nullable();
        })
        .await
}
