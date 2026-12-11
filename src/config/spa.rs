use laravel::config::Section;

/// What the SPA shell needs besides the framework's own settings (ideas/002).
#[derive(Clone, Section)]
pub struct Spa {
    /// Dev only: Angular's dev server, which index.html is fetched from. Unset, it's read from resources/spa/.
    #[env("SPA_DEV_SERVER")]
    pub dev_server: Option<String>,

    /// PrimeNG checks its license in the browser, so the key has to reach it anyway.
    #[env("PRIMEUI_LICENSE")]
    pub primeui_license: Option<String>,

    #[env("APP_LOCALE", default = "sr-Cyrl")]
    pub locale: String,

    /// The languages users can choose in the header (PHP log 006); unset, Serbian in both scripts.
    #[env("APP_LANGUAGES", separator = ",")]
    pub languages: Vec<String>,
}
