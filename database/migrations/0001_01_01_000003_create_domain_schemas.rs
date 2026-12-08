use laravel::db::AnyTransaction;

/// The tables of each domain live in its own schema (PHP log 003). Never dropped: migrate:fresh only empties them.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE SCHEMA IF NOT EXISTS core",
        "CREATE SCHEMA IF NOT EXISTS crm",
        "CREATE SCHEMA IF NOT EXISTS work",
        "CREATE SCHEMA IF NOT EXISTS inventory",
        "CREATE SCHEMA IF NOT EXISTS billing",
    ] {
        tx.query(sql).statement().await?;
    }

    Ok(())
}
