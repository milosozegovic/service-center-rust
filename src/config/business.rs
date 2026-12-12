use laravel::config::Section;

/// The business itself, as its documents show it (PHP log 021).
#[derive(Clone, Section)]
pub struct Business {
    /// Times on documents are in it; the app itself stays in UTC.
    #[env("BUSINESS_TIMEZONE", default = "Europe/Sarajevo")]
    pub timezone: String,
}
