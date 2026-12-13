/// The release this is, from the package's `VERSION` file, such as `2026.12.13-310848e`; `dev` without one (PHP log
/// 022). Read once: an update restarts the process.
pub fn version() -> &'static str {
    static VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();

    VERSION.get_or_init(|| {
        std::fs::read_to_string(laravel::config().app.base_path.join("VERSION"))
            .map(|version| version.trim().to_owned())
            .ok()
            .filter(|version| !version.is_empty())
            .unwrap_or_else(|| "dev".to_owned())
    })
}
