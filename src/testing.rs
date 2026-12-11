use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::enums::core::Role;
use crate::models::User;
use crate::models::core::Role as RoleModel;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

/// Test databases that start with what every new installation gets: the roles, the owner, a location, units and the
/// template, as the PHP tests did.
pub fn configure() -> ApplicationBuilder {
    without_seed().seed_once(crate::seeders::database)
}

/// Test databases without the installation's seed, for tests that seed with settings of their own, such as
/// APP_LOCALE: the seeded databases are shared by every test that uses them, whatever its settings.
pub fn without_seed() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("APP_LANGUAGES", "sr-Cyrl,sr-Latn,en"),
            ("APP_LOCALE", "sr-Cyrl"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("DEFAULT_USER_EMAIL", ""),
            ("DEFAULT_USER_NAME", "Administrator"),
            ("DEFAULT_USER_PASSWORD", "password"),
            ("DEFAULT_USER_USERNAME", "admin"),
            ("FEATURE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

/// Gives a user a role, as spatie's `assignRole` did in the PHP tests.
pub async fn assign_role(user: &User, role: Role) -> laravel::Result<()> {
    let role = RoleModel::first_where(RoleModel::name.eq(role))
        .await?
        .expect("the installation's roles");

    user.roles().attach(&role).await
}
