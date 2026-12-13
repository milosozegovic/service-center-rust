//! Database dumps with PostgreSQL's own tools (PHP log 022): `pg_dump` in its compressed format, without owners and
//! privileges, so a dump restores under any database user.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use tokio::process::Command;

use crate::config::business::Business;
use crate::config::operations::Backup;
use crate::support::host_check::SCHEMAS;

/// A finished dump, and the old ones it removed.
pub struct Dumped {
    pub file: PathBuf,
    pub removed: Vec<PathBuf>,
}

/// Dumps the database into the backups folder, named in business time, so the nightly one is the 03:00 one. A dump
/// that fails leaves nothing behind.
pub async fn backup_database() -> laravel::Result<Dumped> {
    let config = laravel::config();
    let backup = config.section::<Backup>();
    let folder = config.app.base_path.join(&backup.path);
    let now = laravel::now();
    let local = now
        .timestamp()
        .in_tz(&config.section::<Business>().timezone)
        .unwrap_or(now);
    let file = folder.join(format!("service-center-{}.dump", local.strftime("%Y-%m-%d-%H%M%S")));
    let partial = file.with_extension("dump.partial");
    tokio::fs::create_dir_all(&folder).await?;

    let target = Target::of_default_connection()?;
    let output = target
        .command(&backup.pg_dump)
        .args(["--format=custom", "--no-owner", "--no-privileges"])
        .arg(format!("--file={}", partial.display()))
        .arg(&target.dbname)
        .output()
        .await;
    let failure = match &output {
        Ok(output) if output.status.success() => None,
        Ok(output) => Some(error_text(&output.stderr, output.status.code())),
        Err(error) => Some(format!("{}: {error}", backup.pg_dump)),
    };
    if let Some(failure) = failure {
        let _ = tokio::fs::remove_file(&partial).await;
        tracing::error!("Backup failed: {failure}");
        return Err(laravel::Error::msg(format!("Backup failed: {failure}")));
    }

    tokio::fs::rename(&partial, &file).await?;
    let removed = remove_old(&folder, &file, backup.keep_days)?;

    Ok(Dumped { file, removed })
}

/// Dumps older than the days to keep, but never the newest.
fn remove_old(folder: &Path, newest: &Path, keep_days: i64) -> laravel::Result<Vec<PathBuf>> {
    let cutoff = SystemTime::now() - Duration::from_secs(keep_days.max(0) as u64 * 24 * 60 * 60);
    let mut removed = Vec::new();

    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let old = std::fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|modified| modified < cutoff);
        if path != newest && path.extension().is_some_and(|extension| extension == "dump") && old {
            std::fs::remove_file(&path)?;
            removed.push(path);
        }
    }

    Ok(removed)
}

// a newer pg_dump's setting an older server doesn't know, and schemas a host created beforehand
const HARMLESS: [&str; 2] = [
    "unrecognized configuration parameter \"transaction_timeout\"",
    "already exists",
];

/// Replaces the whole database with a dump. Everything is dropped first, not only what's in the dump: a table a later
/// migration created would stay behind, without its migration, and the next update that brings it would fail.
pub async fn restore_database(dump: &Path) -> laravel::Result<()> {
    let config = laravel::config();
    let backup = config.section::<Backup>();

    let tables = db::query!(
        "select schemaname || '.' || tablename from pg_tables \
         where schemaname = any(current_schemas(false))"
    )
    .select_as::<String>()
    .await?;
    // one batch each, so PostgreSQL's notices about what the drops cascade to stay quiet
    let connection = db::default_connection()?;
    let quiet = "set client_min_messages = warning";
    if !tables.is_empty() {
        let quoted: Vec<String> = tables
            .iter()
            .map(|table| {
                table
                    .split('.')
                    .map(|part| format!("\"{part}\""))
                    .collect::<Vec<_>>()
                    .join(".")
            })
            .collect();
        let sql = format!("{quiet}; drop table if exists {} cascade", quoted.join(", "));
        connection.query(AssertSqlSafe(sql)).unprepared().await?;
    }
    for schema in SCHEMAS {
        // a schema the host created and the app doesn't own stays, empty
        let sql = format!("{quiet}; drop schema if exists {schema} cascade");
        let _ = connection.query(AssertSqlSafe(sql)).unprepared().await;
    }

    let target = Target::of_default_connection()?;
    let output = target
        .command(&backup.pg_restore)
        .args(["--no-owner", "--no-privileges"])
        .arg(format!("--dbname={}", target.dbname))
        .arg(dump)
        .output()
        .await
        .map_err(|error| laravel::Error::msg(format!("{}: {error}", backup.pg_restore)))?;

    if !output.status.success() && !only_harmless(&output.stderr, output.status.code()) {
        return Err(laravel::Error::msg(error_text(&output.stderr, output.status.code())));
    }

    Ok(())
}

/// Whether `pg_restore` failed only on errors that don't matter: it exits with 1 when it ignored some.
pub fn only_harmless(stderr: &[u8], code: Option<i32>) -> bool {
    let text = String::from_utf8_lossy(stderr);
    let serious = text
        .lines()
        .filter(|line| line.starts_with("pg_restore: error:"))
        .any(|line| !HARMLESS.iter().any(|harmless| line.contains(harmless)));

    code == Some(1) && !serious
}

fn error_text(stderr: &[u8], code: Option<i32>) -> String {
    let text = String::from_utf8_lossy(stderr).trim().to_owned();

    match (text.is_empty(), code) {
        (false, _) => text,
        (true, Some(code)) => format!("exited with {code}"),
        (true, None) => "was stopped".to_owned(),
    }
}

/// The default connection's database, for PostgreSQL's tools: the URL without its password, which goes in
/// `PGPASSWORD`, so it doesn't show in the list of processes.
struct Target {
    dbname: String,
    password: Option<String>,
}

impl Target {
    fn of_default_connection() -> laravel::Result<Self> {
        let config = laravel::config();
        let connection = config
            .database
            .connections
            .get(&config.database.default)
            .ok_or_else(|| laravel::Error::msg("no default database connection"))?;
        let laravel::config::database::Source::Url(url) = &connection.source else {
            return Err(laravel::Error::msg("the database connection isn't a URL"));
        };
        let mut url = url::Url::parse(url).map_err(|error| laravel::Error::msg(format!("DATABASE_URL: {error}")))?;
        let password = url.password().map(|password| {
            percent_encoding::percent_decode_str(password)
                .decode_utf8_lossy()
                .into_owned()
        });
        let _ = url.set_password(None);

        Ok(Self {
            dbname: url.to_string(),
            password,
        })
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        if let Some(password) = &self.password {
            command.env("PGPASSWORD", password);
        }
        command.kill_on_drop(true);

        command
    }
}
