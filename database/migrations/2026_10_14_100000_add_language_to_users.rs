use laravel::db::AnyTransaction;

/// Unset until the user chooses one in the header; until then the installation's language applies (PHP log 006).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("language").length(10).nullable();
        })
        .await
}
