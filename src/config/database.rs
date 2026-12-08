use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel")
                // migrate:fresh and the test databases' rebuild only wipe the schemas on the search path
                .initialize("SET search_path TO public, core, crm, work, inventory, billing"),
        )
        .apply_env(env);

    database
}
