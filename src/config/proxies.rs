use laravel::config::Section;

/// The proxies whose `X-Forwarded-*` headers are believed: the client's address and HTTPS come from them.
#[derive(Clone, Section)]
pub struct Proxies {
    /// Addresses or networks, or `*` for whichever proxy calls the app; unset, none.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
