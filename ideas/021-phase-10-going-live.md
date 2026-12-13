# 021: Phase 10, going live: the plan

- **Status:** Accepted (2026-12-13, with the recommended choices: the user asked for the phase to be done in full); built on 2026-12-13 ([As built](#as-built-2026-12-13))
- **Date:** 2026-12-13
- **Related:** [010](010-hosting-and-deployment.md), [011](011-roadmap.md#phase-10-going-live), PHP log 022

Everything needed to put the app on a VPS and keep it running there, short of choosing the server and the domain. It builds what [010](010-hosting-and-deployment.md) planned, the same way the PHP version went live (PHP log 022), with what a single binary changes.

## What gets built

**The package:**

- **`make release`** writes `release/service-center-<version>.tar.gz`, from the last commit; `make release-worktree` builds the files as they are, with `-dirty` and the time in the version.
- **Built in Docker** (`docker/release/`): Node 24 builds the Angular app, and Rust builds a static `musl` binary.
- **Contents:**
  - the `service-center` binary, with the migrations, seeders, translations and documents compiled in;
  - `public/`, with the built Angular files, `favicon.ico` and `robots.txt`;
  - `resources/spa/index.html`;
  - empty `storage/` folders;
  - `VERSION`, `.env.production.example`, `bin/deploy`, `docs/deployment.md`;
  - `deploy/`: a systemd unit and a Caddy site to copy.

**The commands:**

| Command | Does |
|---|---|
| `app:install` | creates the app key if there's none, runs the host check and stops on a failure, migrates and seeds, and prints the first account's password if it generated one |
| `app:check` | the host check, with OK, warning or failure for each line; a failure is an error exit |
| `app:backup` | `pg_dump` in its custom format, without owners and privileges, into `storage/app/backups/`, named in business time; keeps 14 days but always the newest |
| `app:restore <dump>` | asks first, goes into maintenance, drops every table and the five schemas, runs `pg_restore`, ignores its two harmless errors, and stays in maintenance until `up` |
| `down`, `up` | maintenance mode on and off |

**The host check** has the PHP version's checks, minus PHP's own:

- **Settings:**
  - it fails without an app key, with debug on in production, or with `SPA_DEV_SERVER` set in production;
  - it warns about plain HTTP, no PrimeUI key, cookies not secure-only, email only logged, and keys missing from `.env`.
- **Files:** it fails when `storage/` isn't writable, or the built SPA is missing.
- **Database:**
  - it fails with no connection, no ICU collations for Serbian, or no right to create the schemas;
  - it warns about PostgreSQL older than 15, and migrations not run.
- **Cron:** it warns when the scheduler hasn't run in 5 minutes.
- **Backups:** it warns when `pg_dump` or `pg_restore` is missing or older than the server, or the newest dump is more than 2 days old.

**The schedule,** from one cron entry:

- **A heartbeat** every minute, which the check reads.
- **The backup** at 03:00 business time: hourly, run only when it's 03:00 in `BUSINESS_TIMEZONE`, as the framework's guide suggests for local times across daylight saving.
- **No queue worker:** nothing is queued yet.

**Maintenance mode:**

- **`down` leaves a marker** in `storage/framework/`, which a middleware reads on every request: 503 with `Retry-After`.
- **What the 503 is:** JSON under `/api`, where the SPA shows "the app is being updated", and elsewhere the maintenance page in the business's language.
- **The server keeps running,** so `bin/deploy` needs no restart to go down.

**`bin/deploy <folder>`:**

- **The first time,** it copies the package and creates `.env` from the template.
- **Afterwards:**
  1. maintenance on;
  2. a backup, or stop without changes;
  3. `rsync --delete`, keeping `.env` and `storage/`;
  4. `migrate --force`;
  5. restart the service;
  6. `app:check`;
  7. maintenance off.

  On a failure it stays down and says how to go back.

**Production settings:**

- **`.env.production.example`:** production values with comments. A test keeps it in step with `.env.example`.
- **Logs:** daily files in `storage/logs`, 14 days, warnings and up. systemd's journal gets the rest.
- **`VERSION`** goes into the page config, so translations reload with each release.
- **Error pages:** the browser's error pages (403, 404, 419, 429, 500, 503) in the business's language, as laravel-lang gave the PHP version.

**`docs/deployment.md`:** the requirements, the first installation, Caddy and systemd, cron, updates, going back, backups and restoring, and troubleshooting.

## Choices

1. **The trial host:**
   - ★ A Debian 12 container with systemd, PostgreSQL 15, Caddy and cron, in `docker/trial/`, so every package can be tried the same way. Its systemd runs: tried on this machine.
   - The other way is by hand on a real VPS, which waits for the go-live.
2. **The package's processor:**
   - ★ The build machine's by default (ARM64 here, which the trial runs natively), and `ARCH=x86_64` for an `x86_64` VPS, built under emulation and timed once.
   - The other way is a cross toolchain such as zig, which is faster but one more tool.
3. **Restarting the service:**
   - ★ A systemd template unit, `service-center@<account>`, and one sudoers line that lets each business's account restart its own. `bin/deploy` restarts it, or runs `SERVICE_RESTART` if that's set.
   - The other way is per-user units with lingering, which need no sudo but behave less predictably over SSH.

## Tests

Rust, as the PHP version's `tests/Feature/Operations/`:

- **The host check's verdicts,** with the settings changed per test.
- **`app:backup`,** with `pg_dump` faked by a script: its arguments, the file, old dumps removed but the newest kept, and a failure leaving nothing.
- **`app:restore`'s** harmless errors.
- **The schedule:** the backup only at 03:00 business time, and not with `BACKUP_ENABLED=false`.
- **Maintenance:**
  - 503 as JSON under `/api`;
  - the page in Serbian elsewhere;
  - `Retry-After`;
  - `up` ending it.
- **The error pages in Serbian,** and JSON under `/api` as before.
- **The `.env` templates,** and `VERSION` in the page config.

## Done when

- **The tests pass,** with `make lint` and `make test`.
- **A trial installation works,** in the trial container:
  1. the first installation with `bin/deploy` and `app:install`;
  2. the service under systemd behind Caddy with HTTPS;
  3. the 13 Playwright tests against it;
  4. an update with a tab left open, which loads the new version's code;
  5. a migration that fails, then going back with `app:restore` and the previous package;
  6. cron's heartbeat and a backup.
- **An `x86_64` package builds,** timed.
- **This record gets an As built,** and [010](010-hosting-and-deployment.md) and [011](011-roadmap.md) their notes, with what's left for parity.

## As built (2026-12-13)

Everything above, with the three recommended choices.

**Where it is:**

- **The commands:** `src/console/operations.rs`: `app:install`, `app:check`, `app:backup`, `app:restore`, `down` and `up`, with the heartbeat and the nightly backup that `src/console/mod.rs` schedules.
- **The rest of the code:**
  - `support::host_check`, `support::maintenance` and `support::release` (the `VERSION` file);
  - `actions::core::backup`: `backup_database` and `restore_database`;
  - the `while_down` middleware;
  - `http::error_pages`, which the error handler's `respond` uses;
  - the `Backup` and `Maintenance` settings in `config::operations`.
- **The package:** `docker/release/` and the `release` targets.
- **On the server:**
  - `bin/deploy`;
  - `deploy/`: `service-center@.service`, `Caddyfile` and `sudoers`;
  - `.env.production.example`;
  - `docs/deployment.md`.
- **The trial:** `docker/trial/`, started with `make trial p=<package>`.

**Checked:**

- **Tests:** `tests/operations.rs` (11):
  - the host check in development and in production;
  - the `.env` templates;
  - a backup with `pg_dump` faked, and a backup that fails;
  - `pg_restore`'s harmless errors;
  - the backup at 03:00 business time in summer and winter, and not when backups are off;
  - maintenance;
  - the error pages;
  - the version in the page config.

  234 Rust tests and the 40 Vitest specs pass, clippy and rustfmt are clean, and `make schema-diff` still matches.
- **The package:** 28.8 MB, built in about 4 minutes the first time and 3 with Docker's caches. The binary is 69 MB, static, and stripped; Typst and its fonts are much of that.
- **`x86_64`:** `ARCH=x86_64 make release-worktree` built under emulation in 12 minutes 40 seconds the first time, a 31 MB package with a static binary. The binary started on an `x86_64` Debian 12, under emulation too. Installing it on a real `x86_64` server is the go-live's.
- **The trial,** on Debian 12 with systemd 252, PostgreSQL 15.20, Caddy 2.6.2 and cron:
  - **The first installation**, as `docs/deployment.md` has it:
    - `bin/deploy`;
    - `.env`;
    - `app:install`, which created the key and passed the check with two warnings: no PrimeUI key, and email only logged;
    - the 20 migrations and the seed, with a generated password;
    - the systemd unit, the sudoers line, Caddy and cron.
  - **Responses through Caddy with HTTPS:**
    - HSTS, secure cookies and the security headers;
    - a year's caching for Angular's hashed files, and `no-store` for the page;
    - 401 JSON from the API, and a 404 for an old script.
  - **Playwright:** all 13 tests, twice: on the first package and on the last.
  - **An update with a tab left open on the dashboard:** opening Inventory afterwards asked for the replaced script, got a 404, reloaded once, and ran the new version. The update took 0.8 seconds, maintenance, backup and restart included.
  - **A migration that fails:** the app stayed in maintenance mode, with 503 JSON from the API and the page in Serbian, and the table the migration before it created was left. `app:restore` with the update's backup, then the previous package's `bin/deploy --no-backup`, removed the table and brought the app back with its data.
  - **A backup that fails:** nothing changed, and the app came back.
  - **`app:restore` without `--force` and without a terminal** refused, and changed nothing.
  - **Cron:** the heartbeat every minute, and a backup of 93 KB, named in business time.

**Found while building:**

- **Laravel Rust has no maintenance mode,** so it's ours: a marker file, a middleware, and `down` and `up`. Under `/api` the 503 is JSON, where Laravel's prerendered page answered every request with HTML; the SPA only reads the status.
- **The framework's health route, `/up`, skips middleware,** so it answers 200 in maintenance mode too. It says the process runs; `docs/deployment.md` says so.
- **The browser's error pages were in English:** the framework's "404 Not Found". `errors.respond` now replaces them with the page in the business's language. The sentences came from the PHP version's `lang/sr_Cyrl.json`, which laravel-lang had filled.
- **Caddy 2.6's `header` has no `>` shorthand,** and `{8}` in a Caddyfile is a placeholder. The site file uses a `defer` block and `+`. In nginx, the same regular expression needs quotes.
- **`app:install` runs the binary's own `key:generate`, `migrate --force` and `db:seed --force`** in child processes: the framework has no call for running migrations from code. So the trial tests the installation, not a Rust test.
- **`storage/framework/` is now in the repository,** like `storage/app/` and `storage/logs/`, as the check expects it.
- **`app:restore` drops the tables in one statement** after `set client_min_messages = warning`, so PostgreSQL's notices about what the drops cascade to don't fill the screen.

**Left for later:**

- **The decisions for the go-live:**
  - the server and the domain;
  - where backups go off the server;
  - PrimeTek's answer about expired Community keys.
- **Building packages in CI,** and running the trial there.
- **A queue worker,** when there's email to send.

**Left for parity** ([011](011-roadmap.md#parity)):

- **CI** that runs the 13 Playwright tests against the Rust backend. Locally they pass against the dev stack and the trial.
- **A list of the PHP version's Pest tests,** each ported or dropped with a reason. The phases ported them area by area; nobody has checked them off one by one yet.
- **The five Fortify operations** in [questions](questions.md), and then `make api-types` regenerating the SPA's types from Rust.
