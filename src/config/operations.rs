use laravel::config::Section;

/// Database dumps (ideas/021), as the PHP version's `config/backup.php`.
#[derive(Clone, Section)]
pub struct Backup {
    /// Off on a host without `pg_dump`, whose own backups take over.
    #[env("BACKUP_ENABLED", default = true)]
    pub enabled: bool,

    #[env("BACKUP_PG_DUMP", default = "pg_dump")]
    pub pg_dump: String,

    #[env("BACKUP_PG_RESTORE", default = "pg_restore")]
    pub pg_restore: String,

    /// Older dumps are removed, but never the newest.
    #[env("BACKUP_KEEP_DAYS", default = 14)]
    pub keep_days: i64,

    /// Relative to the app's folder.
    #[env("BACKUP_PATH", default = "storage/app/backups")]
    pub path: String,
}

/// Where `down` leaves its marker, relative to the app's folder.
#[derive(Clone, Section)]
pub struct Maintenance {
    #[env("APP_MAINTENANCE_FILE", default = "storage/framework/down")]
    pub file: String,
}
