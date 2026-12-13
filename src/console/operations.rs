//! Running the app on a server (ideas/021): installing it, checking the host, backups, and maintenance mode, as the
//! PHP version's `app:` commands (PHP log 022).

use laravel::console::{Console, command};
use laravel::db;

use crate::actions::core::{backup_database, restore_database};
use crate::config::business::Business;
use crate::config::operations::Backup;
use crate::support::host_check::{self, Line, Status};
use crate::support::maintenance;

/// Set up a new installation: the app key, the database and the first account (docs/deployment.md).
#[command("app:install")]
pub async fn install(console: &mut Console) -> laravel::Result<u8> {
    // safe to run again: the migrations and seeders only add what's missing, and an existing first account is kept
    let config = laravel::config();
    let key_made = config.app.key.as_deref().is_none_or(str::is_empty);
    if key_made && !run_self(&["key:generate"]).await? {
        console.error("Not installed: the app key couldn't be created.");
        return Ok(1);
    }

    let mut lines = host_check::run(false).await;
    if key_made {
        lines
            .iter_mut()
            .filter(|line| line.check == "App key")
            .for_each(|line| (line.status, line.detail) = (Status::Ok, "created in .env".to_owned()));
    }
    print(console, &lines);
    if host_check::failed(&lines) {
        console.error("Not installed: fix the failures above, then run ./service-center app:install again.");
        return Ok(1);
    }

    for step in [&["migrate", "--force"][..], &["db:seed", "--force"]] {
        if !run_self(step).await? {
            console.error(format!("Not installed: {} failed.", step.join(" ")));
            return Ok(1);
        }
    }

    console.new_line();
    console.success(format!(
        "Installed. Sign in at {} with the first account above.",
        config.app.url
    ));

    Ok(0)
}

/// Check that this host has everything the app needs (docs/deployment.md).
#[command("app:check")]
pub async fn check(console: &mut Console) -> laravel::Result<u8> {
    let lines = host_check::run(true).await;
    print(console, &lines);

    Ok(u8::from(host_check::failed(&lines)))
}

/// Dump the database into storage/app/backups and remove old dumps (docs/deployment.md).
#[command("app:backup")]
pub async fn backup(console: &mut Console) -> laravel::Result<u8> {
    let base = laravel::config().app.base_path.clone();
    let shown = |path: &std::path::Path| path.strip_prefix(&base).unwrap_or(path).display().to_string();

    match backup_database().await {
        Ok(dumped) => {
            let size = std::fs::metadata(&dumped.file)
                .map(|metadata| metadata.len())
                .unwrap_or(0);
            console.success(format!("Backup: {} ({})", shown(&dumped.file), file_size(size)));
            for removed in dumped.removed {
                console.line(format!("Removed {}", shown(&removed)));
            }

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());
            Ok(1)
        }
    }
}

/// Replace the whole database with a dump from app:backup (docs/deployment.md).
#[command("app:restore")]
pub async fn restore(
    /// A file from app:backup.
    dump: std::path::PathBuf,
    /// Don't ask.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(metadata) = std::fs::metadata(&dump).ok().filter(|metadata| metadata.is_file()) else {
        console.error(format!("No such file: {}", dump.display()));
        return Ok(1);
    };
    let taken = metadata
        .modified()
        .ok()
        .and_then(|modified| laravel::time::Timestamp::try_from(modified).ok())
        .map(|time| local(time, "%d.%m.%Y. %H:%M"))
        .unwrap_or_default();
    let database = db::query!("select current_database()")
        .scalar::<String>()
        .await?
        .unwrap_or_default();

    let question = format!("Replace everything in the database {database} with the backup from {taken}?");
    if !force && !console.confirm(question).default(false).await? {
        return Ok(1);
    }

    maintenance::down().await?;
    if let Err(error) = restore_database(&dump).await {
        console.error("The restore failed, and the app is in maintenance mode:");
        console.line(error.to_string());
        return Ok(1);
    }

    console.success(format!(
        "Restored the backup from {taken}. The app is still in maintenance mode: check it, then run ./service-center up."
    ));

    Ok(0)
}

/// Put the app in maintenance mode: the API answers 503, and pages show the maintenance page.
#[command("down")]
pub async fn down(console: &mut Console) -> laravel::Result<()> {
    maintenance::down().await?;
    console.info("The app is in maintenance mode.");

    Ok(())
}

/// Bring the app out of maintenance mode.
#[command("up")]
pub async fn up(console: &mut Console) -> laravel::Result<()> {
    maintenance::up().await?;
    console.info("The app is live.");

    Ok(())
}

/// The scheduler's mark, which app:check reads to tell whether cron runs.
pub async fn heartbeat() -> laravel::Result<()> {
    let file = host_check::heartbeat_file();
    if let Some(folder) = file.parent() {
        tokio::fs::create_dir_all(folder).await?;
    }
    tokio::fs::write(file, laravel::now().timestamp().to_string()).await?;

    Ok(())
}

/// The nightly backup; a failure is logged by the backup itself.
pub async fn nightly_backup() -> laravel::Result<()> {
    backup_database().await.map(|_| ())
}

/// 03:00 in the business's time zone, whatever daylight saving does: the scheduler only knows UTC, so the backup is
/// scheduled hourly and only this hour runs.
pub async fn backup_due() -> laravel::Result<bool> {
    let config = laravel::config();
    let local = laravel::now().in_tz(&config.section::<Business>().timezone)?;

    Ok(config.section::<Backup>().enabled && local.hour() == 3)
}

fn print(console: &mut Console, lines: &[Line]) {
    console.table(
        ["Check", "", "Detail"],
        lines.iter().map(|line| {
            let status = match line.status {
                Status::Ok => "OK",
                Status::Warning => "Warning",
                Status::Failure => "Failure",
            };
            [line.check.to_owned(), status.to_owned(), line.detail.clone()]
        }),
    );
}

/// Another of this binary's commands, in its own process, with its output shown.
async fn run_self(arguments: &[&str]) -> laravel::Result<bool> {
    let status = tokio::process::Command::new(std::env::current_exe()?)
        .args(arguments)
        .current_dir(&laravel::config().app.base_path)
        .status()
        .await?;

    Ok(status.success())
}

fn local(time: laravel::time::Timestamp, format: &str) -> String {
    let config = laravel::config();

    time.in_tz(&config.section::<Business>().timezone)
        .map(|local| local.strftime(format).to_string())
        .unwrap_or_else(|_| time.strftime(format).to_string())
}

/// `1.2 MB`, as Laravel's `Number::fileSize` wrote it.
fn file_size(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < units.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }

    format!("{size:.1} {}", units[unit])
}
