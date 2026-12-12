use laravel::db::{self, col, values};

/// Sets `position` from the order of the ids, e.g. after the up and down buttons of a settings list (PHP log 017).
pub async fn reorder(table: &str, ids: &[u64]) -> laravel::Result<()> {
    db::transaction(async |_| {
        for (position, id) in ids.iter().enumerate() {
            db::table(table)
                .filter(col("id").eq(*id))
                .update(values! { position: position as i32, updated_at: laravel::now() })
                .await?;
        }

        Ok(())
    })
    .await
}

/// The position for a new row: after the last one.
pub async fn last_position(table: &str) -> laravel::Result<i32> {
    let last: Option<i32> = db::table(table).max("position").await?;

    Ok(last.unwrap_or(0) + 1)
}
