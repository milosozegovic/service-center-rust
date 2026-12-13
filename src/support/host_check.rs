//! What a host must have for the app, checked on the host itself: `app:check`, and before `app:install` (PHP log
//! 022). Each result is OK, a warning, or a failure, which stops an installation. The results are in English, as the
//! PHP version's were, whatever the app's language.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, SystemTime};

use laravel::db;

use crate::config::operations::Backup;
use crate::config::spa::Spa;

pub const SCHEMAS: [&str; 5] = ["core", "crm", "work", "inventory", "billing"];

// the oldest PostgreSQL the PHP version's trial ran on
const MINIMUM_POSTGRES: i64 = 15;

const COLLATIONS: [&str; 3] = ["sr-Cyrl-x-icu", "sr-Latn-x-icu", "und-x-icu"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    Warning,
    Failure,
}

#[derive(Debug)]
pub struct Line {
    pub check: &'static str,
    pub status: Status,
    pub detail: String,
}

pub fn failed(lines: &[Line]) -> bool {
    lines.iter().any(|line| line.status == Status::Failure)
}

/// Before installation, the checks that need the migrated database are left out.
pub async fn run(installed: bool) -> Vec<Line> {
    let mut check = Check::default();

    check.environment();
    check.app_key();
    check.https();
    check.spa();
    check.primeui_license();
    check.mail();
    check.env_keys();
    check.writable();

    if check.database().await {
        check.collations().await;
        check.schemas().await;
        if installed {
            check.migrations().await;
        }
    }
    if installed {
        check.cron();
    }
    check.backup_tools().await;
    if installed {
        check.latest_backup();
    }

    check.lines
}

/// When the scheduler last ran, for the cron check: a file the heartbeat touches every minute.
pub fn heartbeat_file() -> std::path::PathBuf {
    laravel::config().app.storage_path("framework/schedule-heartbeat")
}

#[derive(Default)]
struct Check {
    lines: Vec<Line>,
    postgres: Option<i64>,
}

impl Check {
    fn line(&mut self, check: &'static str, status: Status, detail: impl Into<String>) {
        self.lines.push(Line {
            check,
            status,
            detail: detail.into(),
        });
    }

    fn environment(&mut self) {
        let app = &laravel::config().app;
        let production = app.env.is_production();

        match (production, app.debug) {
            (true, true) => self.line(
                "Environment",
                Status::Failure,
                "APP_DEBUG is on in production: errors show the code and settings",
            ),
            (true, false) => self.line("Environment", Status::Ok, "production"),
            _ => self.line(
                "Environment",
                Status::Warning,
                format!("APP_ENV={}: not a production setup", app.env.as_str()),
            ),
        }
    }

    fn app_key(&mut self) {
        match laravel::config().app.key.as_deref().filter(|key| !key.is_empty()) {
            Some(_) => self.line("App key", Status::Ok, "set"),
            None => self.line(
                "App key",
                Status::Failure,
                "APP_KEY is empty: ./service-center key:generate",
            ),
        }
    }

    fn https(&mut self) {
        let config = laravel::config();

        if !config.app.url.starts_with("https://") {
            return self.line("HTTPS", Status::Warning, "APP_URL is not https://");
        }

        match config.session.secure {
            Some(true) => self.line("HTTPS", Status::Ok, "APP_URL and the session cookie"),
            _ => self.line("HTTPS", Status::Warning, "SESSION_SECURE_COOKIE is not true"),
        }
    }

    fn spa(&mut self) {
        let config = laravel::config();
        let spa = config.section::<Spa>();

        if spa.dev_server.as_deref().is_some_and(|url| !url.is_empty()) {
            return match config.app.env.is_production() {
                true => self.line("SPA", Status::Failure, "SPA_DEV_SERVER is set in production"),
                false => self.line("SPA", Status::Ok, "from the dev server"),
            };
        }

        match config.app.resource_path("spa/index.html").exists() {
            true => self.line("SPA", Status::Ok, "built"),
            false => self.line("SPA", Status::Failure, "not built: resources/spa/index.html is missing"),
        }
    }

    fn primeui_license(&mut self) {
        let config = laravel::config();

        match config
            .section::<Spa>()
            .primeui_license
            .as_deref()
            .filter(|key| !key.is_empty())
        {
            Some(_) => self.line("PrimeUI license", Status::Ok, "set"),
            None => self.line(
                "PrimeUI license",
                Status::Warning,
                "PRIMEUI_LICENSE is empty: the app shows a license banner",
            ),
        }
    }

    fn mail(&mut self) {
        let mailer = laravel::config().mail.default.clone();

        match mailer.as_str() {
            "log" | "array" => self.line(
                "Email",
                Status::Warning,
                format!("MAIL_MAILER={mailer}: emails are not sent"),
            ),
            _ => self.line("Email", Status::Ok, mailer),
        }
    }

    /// A new version can add settings; the defaults cover most, but the template is the list.
    fn env_keys(&mut self) {
        let base = &laravel::config().app.base_path;
        let (env, template) = (base.join(".env"), base.join(".env.production.example"));

        if !env.exists() || !template.exists() {
            let detail = if env.exists() {
                "no template to compare"
            } else {
                "no .env file"
            };
            return self.line(".env", Status::Ok, detail);
        }

        let missing: Vec<String> = env_keys(&template).difference(&env_keys(&env)).cloned().collect();
        match missing.is_empty() {
            true => self.line(".env", Status::Ok, "has every key in .env.production.example"),
            false => self.line(
                ".env",
                Status::Warning,
                format!("missing from .env: {}", missing.join(", ")),
            ),
        }
    }

    fn writable(&mut self) {
        let app = &laravel::config().app;
        let blocked: Vec<String> = ["app", "framework", "logs"]
            .into_iter()
            .filter(|folder| !writable(&app.storage_path(folder)))
            .map(|folder| format!("storage/{folder}"))
            .collect();

        match blocked.is_empty() {
            true => self.line("Writable folders", Status::Ok, "storage/"),
            false => self.line(
                "Writable folders",
                Status::Failure,
                format!("not writable: {}", blocked.join(", ")),
            ),
        }
    }

    async fn database(&mut self) -> bool {
        let version = db::query!("select current_setting('server_version_num')::int")
            .scalar::<i32>()
            .await;
        let major = match version {
            Ok(Some(number)) => i64::from(number) / 10000,
            Ok(None) => 0,
            Err(error) => {
                self.line("Database", Status::Failure, format!("no connection: {error}"));
                return false;
            }
        };
        self.postgres = Some(major);

        match major >= MINIMUM_POSTGRES {
            true => self.line("Database", Status::Ok, format!("PostgreSQL {major}")),
            false => self.line(
                "Database",
                Status::Warning,
                format!("PostgreSQL {major}: older than the tested {MINIMUM_POSTGRES}"),
            ),
        }

        true
    }

    async fn collations(&mut self) {
        let collations = COLLATIONS.to_vec();
        let found = db::query!("select collname from pg_collation where collname in ({...collations})")
            .select_as::<String>()
            .await
            .unwrap_or_default();
        let missing: Vec<&str> = COLLATIONS
            .into_iter()
            .filter(|name| !found.iter().any(|found| found == name))
            .collect();

        match missing.is_empty() {
            true => self.line("Collations", Status::Ok, "ICU, for sorting in Serbian"),
            false => self.line(
                "Collations",
                Status::Failure,
                format!("missing: {}: PostgreSQL needs ICU", missing.join(", ")),
            ),
        }
    }

    async fn schemas(&mut self) {
        let schemas = SCHEMAS.to_vec();
        let existing = db::query!("select count(*) from pg_namespace where nspname in ({...schemas})")
            .scalar::<i64>()
            .await
            .ok()
            .flatten()
            .unwrap_or(0);

        if existing == SCHEMAS.len() as i64 {
            return self.line("Schemas", Status::Ok, format!("all {} exist", SCHEMAS.len()));
        }

        let can_create = db::query!("select has_database_privilege(current_database(), 'CREATE')")
            .scalar::<bool>()
            .await
            .ok()
            .flatten()
            == Some(true);
        match can_create {
            true => self.line("Schemas", Status::Ok, "the database user can create them"),
            false => self.line(
                "Schemas",
                Status::Failure,
                format!(
                    "the database user can't create schemas: create {} beforehand",
                    SCHEMAS.join(", ")
                ),
            ),
        }
    }

    async fn migrations(&mut self) {
        let ran = db::query!("select migration from migrations")
            .select_as::<String>()
            .await;
        let Ok(ran) = ran else {
            return self.line(
                "Migrations",
                Status::Warning,
                "none run yet: ./service-center app:install",
            );
        };
        let registered = crate::app::migrations();
        let pending = registered
            .by_name()
            .keys()
            .filter(|name| !ran.iter().any(|ran| ran == *name))
            .count();

        match pending {
            0 => self.line("Migrations", Status::Ok, "up to date"),
            count => self.line(
                "Migrations",
                Status::Warning,
                format!("{count} not run: ./service-center migrate --force"),
            ),
        }
    }

    fn cron(&mut self) {
        match modified(&heartbeat_file()).filter(|age| *age < Duration::from_secs(5 * 60)) {
            Some(age) => self.line("Cron", Status::Ok, format!("the scheduler ran {}", ago(age))),
            None => self.line(
                "Cron",
                Status::Warning,
                "the scheduler hasn't run in 5 minutes: is the cron entry there?",
            ),
        }
    }

    async fn backup_tools(&mut self) {
        let config = laravel::config();
        let backup = config.section::<Backup>();

        if !backup.enabled {
            return self.line("pg_dump", Status::Ok, "nightly backups are off (BACKUP_ENABLED=false)");
        }

        for (tool, program, setting) in [
            ("pg_dump", &backup.pg_dump, "BACKUP_PG_DUMP"),
            ("pg_restore", &backup.pg_restore, "BACKUP_PG_RESTORE"),
        ] {
            let Some(major) = tool_version(program).await else {
                let without = if tool == "pg_dump" {
                    "no backups"
                } else {
                    "backups can't be restored"
                };
                self.line(tool, Status::Warning, format!("not found ({setting}): {without}"));
                continue;
            };

            match self.postgres.filter(|server| major < *server) {
                Some(server) => self.line(
                    tool,
                    Status::Warning,
                    format!("version {major} is older than PostgreSQL {server}"),
                ),
                None => self.line(tool, Status::Ok, format!("version {major}")),
            }
        }
    }

    fn latest_backup(&mut self) {
        let config = laravel::config();
        let backup = config.section::<Backup>();
        if !backup.enabled {
            return;
        }

        let newest = std::fs::read_dir(config.app.base_path.join(&backup.path))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "dump"))
            .filter_map(|path| modified(&path))
            .min();

        match newest {
            None => self.line("Backups", Status::Warning, "none yet: ./service-center app:backup"),
            Some(age) if age > Duration::from_secs(2 * 24 * 60 * 60) => {
                self.line("Backups", Status::Warning, format!("the newest is from {}", ago(age)));
            }
            Some(age) => self.line("Backups", Status::Ok, format!("the newest is from {}", ago(age))),
        }
    }
}

/// The keys an env file sets.
pub fn env_keys(path: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.split_once('=').map(|(key, _)| key.trim()))
        .filter(|key| key.starts_with(|first: char| first.is_ascii_uppercase()))
        .filter(|key| {
            key.chars()
                .all(|char| char.is_ascii_uppercase() || char.is_ascii_digit() || char == '_')
        })
        .map(str::to_owned)
        .collect()
}

fn writable(folder: &Path) -> bool {
    let probe = folder.join(".write-check");
    let written = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);

    written
}

/// How long ago a file changed.
fn modified(path: &Path) -> Option<Duration> {
    let changed = std::fs::metadata(path).ok()?.modified().ok()?;

    Some(SystemTime::now().duration_since(changed).unwrap_or_default())
}

/// The major version a PostgreSQL tool prints, such as 15 for `pg_dump (PostgreSQL) 15.10`.
async fn tool_version(program: &str) -> Option<i64> {
    let output = tokio::process::Command::new(program)
        .arg("--version")
        .output()
        .await
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let version = text
        .split_whitespace()
        .find(|word| word.starts_with(|char: char| char.is_ascii_digit()))?;

    version.split('.').next()?.parse().ok()
}

/// "3 minutes ago", as Carbon's `diffForHumans` wrote it in English.
pub fn ago(age: Duration) -> String {
    let seconds = age.as_secs();
    let (count, unit) = match seconds {
        0..60 => (seconds, "second"),
        60..3600 => (seconds / 60, "minute"),
        3600..86400 => (seconds / 3600, "hour"),
        _ => (seconds / 86400, "day"),
    };

    format!("{count} {unit}{} ago", if count == 1 { "" } else { "s" })
}
