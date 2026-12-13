# 010: Hosting and deployment of a Rust binary

- **Status:** Accepted. The kind of host is accepted: a small VPS ([Q4](questions.md#q4-production-hosting)). Phase 0 confirmed a static `musl` build ([As built](#as-built-2026-12-08)), and Phase 10 built the rest ([021](021-phase-10-going-live.md#as-built-2026-12-13)).
- **Date:** 2026-12-07
- **Related:** [001](001-the-port.md), [002](002-architecture.md), PHP log 012, 013, 022

The PHP version was built to run on any PHP host, shared hosting included: no Docker, no Node, no long-running process, only one cron entry (PHP log 013). A Rust backend changes the premise. It's one program with its own HTTP server, and it has to stay running. Shared PHP hosting is out. In return, the server needs neither PHP nor Composer nor a web server that knows about PHP.

What stays from the PHP log:

- one installation per business, each with its own domain and database (PHP log 012);
- manual deployment of a package built on a development machine;
- nightly backups, a backup before every update, and a restore command (PHP log 022);
- an install command, a host check, and a written deployment guide.

## Where it can run

| Option | What runs where | For | Against |
|---|---|---|---|
| **A small Linux VPS** (chosen) | the binary as a systemd service, Caddy in front for HTTPS (automatic Let's Encrypt), PostgreSQL on the same machine, cron for the scheduler | cheapest; full control; several businesses' installations fit on one small server, since the Rust process needs little memory | we keep the server up to date |
| A container host | the same binary in a small Docker image; the database managed or in a container | the same image locally, in CI and in production | one more layer to learn and run; images to store |
| Laravel Cloud | Laravel Rust is supported directly: managed scheduler, queues and databases | nothing to run ourselves | a paid app per business; ties us to one provider while the framework is in beta |

**Chosen ([Q4](questions.md#q4-production-hosting)):** a VPS (Debian 12 or Ubuntu 24.04) with Caddy and PostgreSQL 15 or newer. Several installations can share it: a folder, a database, a port and a systemd unit per business, and a Caddy site per domain.

## Requirements (to finalize in Phase 10)

- **64-bit Linux,** x86_64 or ARM64; the build targets one of them.
- **PostgreSQL 15 or newer, built with ICU,** as before. The database user must be able to create schemas, or the five schemas must exist.
- **`pg_dump` and `pg_restore`** at least as new as the server, for the app's own backups.
- **A reverse proxy that ends HTTPS:** Caddy (recommended), nginx or a load balancer. The app listens on `127.0.0.1:<port>`.
- **systemd** (or any process supervisor) to keep the app running, and **cron** for the scheduler.
- **SSH** with `bash`, `tar` and `rsync`.

## The package

- **`make release`** writes `release/service-center-<version>.tar.gz`. The version is the commit's date and hash, as before (`2026.12.07-abc1234`), and `make release-worktree` builds the files as they are with `-dirty` and the time.
- **Built in Docker,** never on the host:
  1. Node 24: `npm ci` and `ng build`;
  2. Rust: `cargo build --release --locked` for the server's target. A static `musl` binary runs on any Linux, while a `glibc` binary built on Debian 12 runs on Debian 12 and Ubuntu 22.04 or newer. Phase 0 checks whether everything builds for `musl`, and that's the default if it does.
- **Contents:**
  - the `service-center` binary, with the migrations, seeders, translations and document templates compiled in;
  - `public/`, with the built Angular files and `robots.txt`;
  - `resources/spa/index.html`, which the shell reads, and `resources/views/` (error and maintenance pages);
  - empty `storage/` folders;
  - `VERSION`, `.env.production.example`, `bin/deploy`, `docs/deployment.md`;
  - examples of a systemd unit and a Caddy site.
- **Laravel Rust needs `public/`, `resources/views/` and `storage/` next to the binary,** and the process must start in that folder or have `APP_BASE_PATH` set. The systemd unit sets `WorkingDirectory`.

## Installing and updating

**First installation:**

1. Create the database and its user.
2. Unpack the package and run `bin/deploy ~/service-center`. It copies the files into place and creates `.env` from the template.
3. Fill in `.env`: `APP_URL`, `DATABASE_URL`, `SERVER_PORT`, `PRIMEUI_LICENSE`.
4. Run `./service-center app:install`. It:
   - creates the app key if there's none;
   - runs the host check, and stops on a failure;
   - runs the migrations and the installation's seeders;
   - prints the first account's password if it generated one.
5. Install the systemd unit and the Caddy site from the examples, and add the cron entry.

**Updates:** unpack the new package and run its `bin/deploy` with the same folder. It:

1. switches on maintenance mode, so the API answers 503 and pages show the maintenance page in the business's language;
2. takes a backup, and stops before changing anything if that fails;
3. replaces the files with `rsync --delete`, keeping `.env` and `storage/`;
4. runs `migrate --force`, then restarts the service;
5. runs the host check, and switches maintenance mode off.

**Going back:** Laravel Rust's migrations have no `down()`, so going back always means `app:restore` with the dump taken before the update, then deploying the previous package. The PHP version had already found that rolling back migrations wasn't safe and restored from the dump instead, so nothing is lost (PHP log 022).

**Restarting the service** needs either `sudo` for that one unit or a per-user systemd unit (`systemctl --user`, with lingering on). This is decided with the host.

## Scheduled jobs and the queue

- **One cron entry:** `* * * * * cd ~/service-center && ./service-center schedule:run`.
- **The schedule, as before:**
  - the nightly backup at 03:00 business time;
  - a heartbeat every minute, which the host check reads.

  Laravel Rust's scheduler works in UTC, so "03:00 in `Europe/Sarajevo`" needs care around daylight saving: either a time-zone option if the scheduler has one, or an hourly task that runs only when it's 03:00 in the business's time zone.
- **The queue:** the `database` driver, as before. Nothing is queued yet. When email arrives, a `queue:work` systemd service is simpler than the PHP version's every-minute `queue:work --stop-when-empty`, now that a long-running process is allowed.

## Backups

The same design as the PHP version (PHP log 022): `app:backup` runs `pg_dump` in the custom format, without owners and privileges, into `storage/app/backups/`. It keeps 14 days but always keeps the newest. `app:restore <dump>` drops the tables and schemas and runs `pg_restore`, ignoring the two harmless errors the PHP version found. Copying dumps off the server is still open.

## The host check: `app:check`

The PHP checks, minus PHP's own:

| Check | Fails when | Warns when |
|---|---|---|
| Settings | no app key, debug on in production, `SPA_DEV_SERVER` set in production | not HTTPS, no PrimeUI key, cookies not secure-only, mail only logged, `.env` lacks keys from the template |
| Files | `storage/` isn't writable; `public/` or `resources/spa/index.html` is missing | |
| Database | no connection, no ICU collations for Serbian, can't create the schemas | PostgreSQL older than 15, migrations pending |
| Cron | | no heartbeat in the last 5 minutes (after installation) |
| Backups | | `pg_dump` missing or older than the server, the newest backup older than 2 days |

## Production settings

- **`.env.production.example`,** with production values and comments, as before. A test keeps it in step with `.env.example`.
- **Security headers:**
  - Laravel Rust already sends `X-Content-Type-Options: nosniff`;
  - our middleware sets `X-Frame-Options: DENY` (the framework's default is `SAMEORIGIN`), `Referrer-Policy: same-origin`, `X-Robots-Tag: noindex, nofollow`, and HSTS on HTTPS in production;
  - `robots.txt` disallows everything.
- **Trusted proxies:** `TRUSTED_PROXIES`, passed to the framework's `trust_proxies`. Behind Caddy on the same machine that's `127.0.0.1`.
- **Trusted hosts:** Laravel Rust only accepts the `APP_URL` host in production, which is what we want.
- **Logs:** the `daily` channel in `storage/logs`, 14 days, `warn` and up.
- **Static files:** the reverse proxy (or the app) lets browsers keep Angular's hashed files for a year; the page itself is `no-store`.

## As built (2026-12-08)

Spike S10 ([011](011-roadmap.md#phase-0-as-built-2026-12-08)), on an ARM Mac in the dev container:

| Build | Time | Size | Links to |
|---|---|---|---|
| Release, `aarch64-unknown-linux-gnu` | 74 s | 27 MB | glibc, libm, libgcc |
| Release, `aarch64-unknown-linux-musl` | 71 s | 26 MB stripped | nothing: static |

- **The `musl` build works** with only `musl-tools` and the Rust target added. It runs its commands (`route:list`), and mimalloc keeps musl's slow allocator out of the way. So `musl` is the package's default, as planned.
- **Still open for Phase 10:** the VPS will probably be `x86_64`. From an ARM Mac that means either an emulated `linux/amd64` build container, which is slower, or a cross toolchain. Both are to measure then.
- **Phase 10 settled it** ([021](021-phase-10-going-live.md#as-built-2026-12-13)): the package is for the build machine's processor, and `ARCH=x86_64` builds under emulation. The service is a systemd template unit, `service-center@<account>`, restarted through one sudoers line; the backup runs hourly and only at 03:00 business time; and Laravel Rust's lack of a maintenance mode is made up for with a marker file and a middleware.
