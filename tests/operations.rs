//! Running the app on a server (ideas/021), as the PHP version's `tests/Feature/Operations/`.

use std::path::{Path, PathBuf};

use app::actions::core::only_harmless;
use app::console::operations::backup_due;
use app::support::host_check::{self, Status, env_keys};
use laravel::Application;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

/// A folder of the test's own, for files that would otherwise be shared by tests running at the same time.
fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("service-center-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a scratch folder");

    folder
}

/// Without the test database, which `refresh_database` refuses to touch in production: the checks only read.
fn production() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_ENV", "production")
        .with_env("APP_DEBUG", "true")
        .with_env("SPA_DEV_SERVER", "http://frontend:4200")
        .create()
}

#[laravel::test]
async fn checks_the_host_without_failing_in_development(_app: Application) -> laravel::Result<()> {
    let lines = host_check::run(true).await;
    let status = |check: &str| lines.iter().find(|line| line.check == check).map(|line| line.status);

    assert!(!host_check::failed(&lines), "{lines:#?}");
    assert_eq!(status("Environment"), Some(Status::Warning));
    assert_eq!(status("Database"), Some(Status::Ok));
    assert_eq!(status("Collations"), Some(Status::Ok));
    assert_eq!(status("Schemas"), Some(Status::Ok));
    assert_eq!(status("Migrations"), Some(Status::Ok));
    assert_eq!(status("Writable folders"), Some(Status::Ok));

    Ok(())
}

#[laravel::test(app = production)]
async fn fails_debug_and_the_dev_server_in_production(_app: Application) -> laravel::Result<()> {
    let lines = host_check::run(false).await;
    let failures: Vec<&str> = lines
        .iter()
        .filter(|line| line.status == Status::Failure)
        .map(|line| line.check)
        .collect();

    assert_eq!(failures, ["Environment", "SPA"]);
    assert!(
        lines.iter().all(|line| line.check != "Cron"),
        "cron waits for the installation"
    );

    Ok(())
}

#[test]
fn keeps_the_production_template_in_step_with_the_dev_one() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Docker builds DATABASE_URL from the DB_ settings, and the SPA comes from Angular's dev server
    let dev_only = [
        "SPA_DEV_SERVER",
        "DB_CONNECTION",
        "DB_DATABASE",
        "DB_USERNAME",
        "DB_PASSWORD",
    ];

    let production = env_keys(&root.join(".env.production.example"));
    let missing: Vec<String> = env_keys(&root.join(".env.example"))
        .into_iter()
        .filter(|key| !production.contains(key) && !dev_only.contains(&key.as_str()))
        .collect();

    assert!(missing.is_empty(), "not in .env.production.example: {missing:?}");
    for key in [
        "APP_ENV",
        "DATABASE_URL",
        "SESSION_SECURE_COOKIE",
        "BACKUP_ENABLED",
        "SERVER_PORT",
    ] {
        assert!(production.contains(key), "{key}");
    }
}

/// `pg_dump` as a script that writes what it was given next to the dump.
fn fake_pg_dump(folder: &Path, fails: bool) -> PathBuf {
    let script = folder.join("pg_dump");
    let body = if fails {
        "echo 'pg_dump: error: connection refused' >&2; exit 1".to_owned()
    } else {
        format!(
            "for argument in \"$@\"; do case \"$argument\" in --file=*) file=\"${{argument#--file=}}\";; esac; done\n\
             echo \"$@ PGPASSWORD=$PGPASSWORD\" > {}\n\
             echo dump > \"$file\"",
            folder.join("arguments").display()
        )
    };
    std::fs::write(&script, format!("#!/bin/sh\n{body}\n")).expect("the script");
    std::process::Command::new("chmod")
        .args(["+x", &script.display().to_string()])
        .status()
        .expect("chmod");

    script
}

fn backups(name: &str, fails: bool) -> (Application, PathBuf) {
    let folder = scratch(name);
    let app = app::testing::configure()
        .with_env("BACKUP_PATH", folder.join("backups").display().to_string())
        .with_env("BACKUP_PG_DUMP", fake_pg_dump(&folder, fails).display().to_string())
        .create();

    (app, folder)
}

fn dumps(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder.join("backups"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();

    names
}

fn backing_up() -> Application {
    backups("backup", false).0
}

#[laravel::test(app = backing_up)]
async fn dumps_the_database_and_removes_dumps_older_than_two_weeks(app: Application) -> laravel::Result<()> {
    let folder = std::env::temp_dir().join(format!("service-center-backup-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("backups"))?;
    let old = folder.join("backups/service-center-2026-01-01-030000.dump");
    std::fs::write(&old, "old")?;
    std::process::Command::new("touch")
        .args(["-d", "20 days ago", &old.display().to_string()])
        .status()?;
    std::fs::write(folder.join("backups/service-center-recent.dump"), "recent")?;

    app.command("app:backup")
        .await
        .assert_successful()
        .assert_error_output_contains("Backup: ");

    let names = dumps(&folder);
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(names.contains(&"service-center-recent.dump".to_owned()));
    assert!(names.iter().all(|name| !name.starts_with("service-center-2026-01-01")));
    let arguments = std::fs::read_to_string(folder.join("arguments"))?;
    for expected in ["--format=custom", "--no-owner", "--no-privileges", "postgres://"] {
        assert!(arguments.contains(expected), "{expected} in {arguments}");
    }
    let url = arguments
        .split_whitespace()
        .find(|argument| argument.starts_with("postgres"))
        .unwrap_or_default();
    assert!(
        !url.contains("secret"),
        "the password stays out of the arguments: {url}"
    );

    Ok(())
}

fn failing_backup() -> Application {
    backups("failing-backup", true).0
}

#[laravel::test(app = failing_backup)]
async fn leaves_nothing_behind_when_the_dump_fails(app: Application) -> laravel::Result<()> {
    let folder = std::env::temp_dir().join(format!("service-center-failing-backup-{}", std::process::id()));

    app.command("app:backup")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("connection refused");

    assert_eq!(dumps(&folder), Vec::<String>::new());

    Ok(())
}

#[test]
fn ignores_only_pg_restores_harmless_errors() {
    let harmless = b"pg_restore: error: could not execute query: ERROR:  unrecognized configuration parameter \"transaction_timeout\"\n\
                     pg_restore: error: could not execute query: ERROR:  schema \"core\" already exists\n\
                     pg_restore: warning: errors ignored on restore: 2\n";
    let serious = b"pg_restore: error: could not execute query: ERROR:  relation \"x\" does not exist\n";

    assert!(only_harmless(harmless, Some(1)));
    assert!(!only_harmless(serious, Some(1)));
    assert!(!only_harmless(b"", Some(2)));
}

fn without_backups() -> Application {
    app::testing::configure().with_env("BACKUP_ENABLED", "false").create()
}

#[laravel::test]
async fn backs_up_at_three_in_the_morning_business_time_summer_and_winter(app: Application) -> laravel::Result<()> {
    for (time, due) in [
        ("2026-07-01T01:00:00Z", true),
        ("2026-07-01T02:00:00Z", false),
        ("2026-12-01T02:00:00Z", true),
        ("2026-12-01T01:00:00Z", false),
    ] {
        app.travel_to(time.parse::<Timestamp>()?);

        assert_eq!(backup_due().await?, due, "{time}");
    }

    Ok(())
}

#[laravel::test(app = without_backups)]
async fn doesnt_back_up_when_backups_are_off(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-07-01T01:00:00Z".parse::<Timestamp>()?);

    assert!(!backup_due().await?);

    Ok(())
}

fn maintained() -> Application {
    let folder = scratch("maintenance");

    app::testing::configure()
        .with_env("APP_MAINTENANCE_FILE", folder.join("down").display().to_string())
        .create()
}

#[laravel::test(app = maintained)]
async fn answers_503_in_maintenance_mode_until_its_back_up(app: Application) -> laravel::Result<()> {
    app.command("down").await.assert_successful();

    app.get("/api/user")
        .header("accept", "application/json")
        .await
        .assert_status(503)
        .assert_header("retry-after", "60")
        .assert_exact_json(json!({ "message": "Service Unavailable" }));
    let page = app.get("/login").await;
    page.assert_status(503);
    assert!(
        page.text()
            .contains("Апликација се ажурира. Покушајте поново за минут.")
    );
    // the framework's health route skips middleware: it says the process runs
    app.get("/up").await.assert_ok();

    app.command("up").await.assert_successful();

    app.get("/api/user")
        .header("accept", "application/json")
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn shows_the_browsers_error_pages_in_the_businesss_language(app: Application) -> laravel::Result<()> {
    let page = app.get("/nothing.pdf").await;

    page.assert_not_found()
        .assert_header("x-robots-tag", "noindex, nofollow");
    assert!(page.text().contains("Није пронађено."), "{}", page.text());
    app.get("/api/nothing")
        .await
        .assert_not_found()
        .assert_exact_json(json!({ "message": "Not Found" }));

    Ok(())
}

#[laravel::test]
async fn puts_the_release_in_the_page_config(app: Application) -> laravel::Result<()> {
    let page = app.get("/login").await;

    page.assert_ok();
    assert!(page.text().contains(r#""version":"dev""#), "without a VERSION file");

    Ok(())
}
