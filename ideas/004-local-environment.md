# 004: Local development environment

- **Status:** Proposed. The local domain is accepted ([Q6](questions.md#q6-the-local-domain)). Set up on 2026-12-08 ([As built](#as-built-2026-12-08)).
- **Date:** 2026-12-07
- **Related:** [002](002-architecture.md), [003](003-database-and-migrations.md), [009](009-tests-and-ci.md), PHP log 004

A new project with its own containers, volumes, database and domain. It reuses the PHP project's ideas (everything in Docker, a trusted local HTTPS domain, nothing to change on the host) and none of its containers.

## Requirements

- **Everything runs in Docker,** including the Rust toolchain and Laravel Rust's `laravel` CLI. The host has no Rust, and its `laravel` command is the older PHP installer, which can't create Rust projects.
- **`https://service-center-rust.localhost`,** with a trusted mkcert certificate, as in the PHP project. `*.localhost` resolves to the machine by itself.
- **It can run next to the PHP stack,** so the two versions can be compared side by side during the port. The ports below are chosen for that.

## Services

| Service | Image | Role | Host ports |
|---|---|---|---|
| `web` | `nginx:1.30-alpine` | HTTPS for `service-center-rust.localhost`: TLS, static files, proxies to `app` and to `frontend` | `HTTP_PORT` (default 80), `HTTPS_PORT` (default 443) |
| `app` | our Rust dev image | builds and runs the backend, rebuilding when a `.rs` file changes; listens on `app:8000` | none |
| `frontend` | `node:24-slim` | `ng serve` dev server, reached through `web` | none |
| `db` | `postgres:18-alpine` | databases `service_center` and `service_center_testing` | `127.0.0.1:${FORWARD_DB_PORT:-5433}` |
| `e2e` (profile) | Playwright's image, 1.63.0 | Playwright against the running app (`make e2e`) | none |

- **Next to the PHP stack:** set `HTTP_PORT=8080` and `HTTPS_PORT=8443` in `.env`, and the app is at `https://service-center-rust.localhost:8443`. The database's host port is 5433 by default, so it doesn't clash with the PHP project's 5432.
- **No mail catcher:** Laravel Rust has no SMTP transport, so Mailpit can't receive anything. Mail goes to the log locally (`MAIL_MAILER=log`) until a provider is chosen ([questions](questions.md)).
- **Later, if needed:** a `queue` service running `queue:work`, and a scheduler. Neither is needed until something is queued or scheduled in development.

## The Rust dev image

`docker/app/Dockerfile`, `dev` target:

- **Base:** `rust:1.99-bookworm`, the minimum Laravel Rust 0.2 needs. Pinned to an exact version in `rust-toolchain.toml` once scaffolded, so CI and the release build use the same compiler.
- **Tools:**
  - the `laravel` CLI, from `laravel.com/install.sh`, for `laravel new`, `make:migration` and the framework's commands;
  - `cargo-watch` (or `watchexec`), to rebuild and restart on save;
  - `postgresql-client-18`, for `schema:dump`, the schema comparison and the import from the PHP database ([003](003-database-and-migrations.md));
  - `mold`, a faster linker, and `clang`.
- **Runs as the host user** (`HOST_UID`/`HOST_GID` from the Makefile), so files written to the bind mount keep the host's ownership, as in the PHP project.
- **Command:** `cargo watch -x run`, so saving a `.rs` file rebuilds the binary and restarts the server. The server listens on `0.0.0.0:8000` (`SERVER_HOST`, `SERVER_PORT`).

**Build speed** is the main risk of developing in a container on macOS:

- `target/` and Cargo's registry are **named volumes**, not part of the bind mount. Compiling into a Docker Desktop bind mount is several times slower, and the host doesn't need the build output.
- The dev profile keeps debug info small (`debug = "line-tables-only"`) and links with `mold`.
- How long a rebuild takes after a one-line change is measured in Phase 0. If it's too slow, the fallbacks are `sccache`, splitting the code into a few workspace crates so a change rebuilds less, or running `cargo` on the host just for the inner loop.

## Request routing (dev)

`docker/web/default.conf` keeps the PHP project's rules, with `proxy_pass http://app:8000` where it had FastCGI:

| Order | Request | Goes to |
|---|---|---|
| 1 | `/api/`, `/documents/`, `/up` | `app`, even when the path looks like a file |
| 2 | Vite internals (`/@vite/…`, `/@fs/…`, `/@ng/…`) and paths with a file extension | a file in `public/` if there is one, otherwise the Angular dev server |
| 3 | WebSocket upgrades (live reload) | the Angular dev server |
| 4 | everything else (`/`, `/work-orders/42`) | a file in `public/` if there is one, otherwise `app`, which answers with the SPA shell |

- **The shell's dev source:** with `SPA_DEV_SERVER=http://frontend:4200` set, the backend fetches Angular's `index.html` from the dev server for every page load. Unset, it reads `resources/spa/index.html`, as in a release ([002](002-architecture.md#how-the-spa-is-served)).
- **nginx resolves the containers on every request** (`resolver 127.0.0.11`), so a restarted `app` doesn't leave it pointing at an old address. This matters more than in the PHP project, because `app` restarts on every save.
- **While `app` rebuilds,** nginx answers 502. The SPA's own requests already show a "can't reach the server" toast for that; a page load just needs a refresh.

## Files and volumes

- The repository is bind-mounted into `app` at `/app` and into `web` (read-only, for `public/`).
- `frontend/` is bind-mounted into `frontend`, with `node_modules` in a named volume, as before.
- Named volumes: `cargo_registry`, `target`, `frontend_node_modules`, `db_data` (at `/var/lib/postgresql`, the Postgres 18 layout).
- **One `.env`** at the root, read by Compose for `${…}` and by the app. Compose passes `app` a `DATABASE_URL` built from `DB_DATABASE`, `DB_USERNAME` and `DB_PASSWORD`, which the Postgres container uses too; process variables override `.env` in Laravel Rust.
- `docker/postgres/init/` creates `service_center_testing` on a new volume; `make test-db` creates it on an existing one.

## Developer commands (Makefile)

| Command | Does |
|---|---|
| `make up` / `make down` | creates `.env` and the certificate if missing, then starts or stops the stack |
| `make certs` | `mkcert service-center-rust.localhost "*.service-center-rust.localhost"` into `docker/certs/` (git-ignored) |
| `make sh` | a shell in `app` |
| `make app c="migrate"` | one of the app's console commands (`cargo run -- migrate`): `migrate`, `migrate:fresh --seed`, `db:seed demo`, `app:install`, … |
| `make cargo c="add …"` | `cargo` in `app` |
| `make npm c="…"` / `make ng c="g c pages/…"` | npm and the Angular CLI in `frontend`, as before |
| `make fresh` | `migrate:fresh --seed` |
| `make demo` | the demo data (`db:seed demo`) |
| `make api-types` | the OpenAPI document from the Rust code, then the TypeScript types ([005](005-api-contract-and-frontend.md#generated-types)) |
| `make test` | `cargo test` and Vitest; `make test-rust c="clients"` or `make test-js` for one side |
| `make e2e` | Playwright against the running app |
| `make format` / `make lint` | `cargo fmt` and Prettier / `cargo clippy` |
| `make schema-diff` | the Rust schema compared with the PHP one ([003](003-database-and-migrations.md#checking-the-schema)) |
| `make import-php-data` | the PHP database's data copied in ([003](003-database-and-migrations.md#importing-the-php-data)) |
| `make release` | the server package ([010](010-hosting-and-deployment.md#the-package)) |
| `make logs` | follows the logs |

## To check during Phase 0

- [ ] The certificate is trusted, and the app loads at `https://service-center-rust.localhost`.
- [ ] The Angular dev server works behind nginx: assets, live reload, style updates.
- [ ] A one-line change in a handler is running again within an acceptable time (target: under 15 seconds).
- [ ] Both stacks run at once, with the Rust one on 8443 and 5433.

## As built (2026-12-08)

The environment above, with these differences:

- **Rust 1.100.1** (`rust:1.100.1-bookworm`), the current stable, matching `rust-toolchain.toml`.
- **No `laravel` CLI:** the app's commands run as `cargo run -- <command>` (`make app c="…"`), and nothing else needs it ([011](011-roadmap.md#phase-0-as-built-2026-12-08)).
- **watchexec 2.8.0 instead of cargo-watch,** which is no longer maintained. It's the static `musl` build, because the `glibc` one needs a newer glibc than Debian 12 has.
  - The `app` container runs `watchexec --restart` on `src/`, `database/`, `Cargo.toml`, `Cargo.lock` and `.env`.
  - `Cargo.lock` has to exist before the first start.
- **mold through gcc's `-fuse-ld=mold`,** so no clang.
- **Build output:**
  - `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` point into the `cargo_build` volume;
  - the registry is in `cargo_registry`;
  - both folders exist in the image with the dev user as owner, so new volumes take that ownership. When Docker created the mount point instead, it belonged to root and cargo couldn't write.
- **nginx uses the image's template mechanism,** so the HTTP-to-HTTPS redirect knows `HTTPS_PORT`. It leaves the port out when it's 443.
- **`make .env`** writes a fresh `APP_KEY` (`base64:` and 32 random bytes) into the copy of `.env.example`.

**The Phase 0 checklist:**

- [x] The certificate is trusted, and the app loads at `https://service-center-rust.localhost` (curl without `-k`, and Chrome).
- [x] The Angular dev server works behind nginx: the app, its assets and its translations load. Live reload and style updates weren't tried.
- [x] A one-line change in a handler is running again in about 1.3 seconds of compiling, well under the 15-second target.
- [ ] Both stacks at once: not tried, since the PHP stack wasn't running. The ports are set up for it (8443 and 5433).
