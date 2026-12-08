use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").nullable().unique();
            table.string("username").nullable().unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.timestamps();

            // staff without email sign in with a username, so either one is enough
            table.check("users_email_or_username", col("email").is_not_null() | col("username").is_not_null());
        })
        .await?;

    // Laravel Rust's layout, not the PHP version's: last_activity is a timestamp (ideas/003)
    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
