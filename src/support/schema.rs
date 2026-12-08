use laravel::db::AnyTransaction;
use laravel::db::sqlx::AssertSqlSafe;

/// Makes the columns `timestamp(0) with time zone`, as PHP's `timestampsTz()`, `softDeletesTz()` and `timestampTz()`
/// made them: the schema builder has no such type (ideas/003).
pub async fn timestamptz(tx: &mut AnyTransaction<'_>, table: &str, columns: &[&str]) -> laravel::Result<()> {
    let changes: Vec<String> = columns
        .iter()
        .map(|column| format!("ALTER COLUMN {column} TYPE timestamp(0) with time zone"))
        .collect();

    // the table and columns are the migrations' own literals
    let sql = format!("ALTER TABLE {table} {}", changes.join(", "));
    tx.query(AssertSqlSafe(sql)).statement().await?;

    Ok(())
}
