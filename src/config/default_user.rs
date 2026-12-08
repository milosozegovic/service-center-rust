use laravel::config::Section;

/// The installation's first account, which the seed creates as its Owner (PHP log 011).
#[derive(Clone, Section)]
pub struct DefaultUser {
    #[env("DEFAULT_USER_NAME", default = "Administrator")]
    pub name: String,

    #[env("DEFAULT_USER_USERNAME", default = "admin")]
    pub username: Option<String>,

    #[env("DEFAULT_USER_EMAIL")]
    pub email: Option<String>,

    /// Unset, the seed generates one and prints it once.
    #[env("DEFAULT_USER_PASSWORD")]
    pub password: Option<String>,
}
