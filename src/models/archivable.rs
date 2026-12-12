use laravel::time::Timestamp;

/// Configuration is archived rather than deleted (PHP log 017): no longer offered for new data, while what points to it
/// keeps it. Archiving again keeps the first date.
pub fn archived_at(current: Option<Timestamp>, archived: bool) -> Option<Timestamp> {
    archived.then(|| current.unwrap_or_else(|| laravel::now().timestamp()))
}
