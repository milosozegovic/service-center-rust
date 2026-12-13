# Service Center (Laravel Rust)

A management system for small service businesses: work orders, clients and their tools, inventory, the intake slip. This repository rebuilds the PHP version (Laravel 13 + Angular, in the sibling `service-center` repository, reference commit `dd0b4df`) on Laravel Rust 0.2, keeping its database schema, its `/api` contract and its Angular app.

## Read first

- `ideas/` is the decision log and the plan. Start with `ideas/README.md`, `ideas/011-roadmap.md` (the phases, and what's done) and the record for the area you're working on. Open questions are in `ideas/questions.md`.
- **Parity first.** Until the Rust version does everything the PHP version does, port its behavior as it is, with the PHP code and tests as the spec. Changes wait until after parity (`ideas/001-the-port.md`).
- The PHP repository is a frozen reference: read its code, migrations, tests and `ideas/` (cited as "PHP log NNN") freely, but don't change it.
- **The repository is public.** No secrets, `.env` files, client data, database dumps or the PrimeUI license key, and nothing about other projects or anyone's employer.

## Layout

- `src/` is the backend, organized by domain (`core`, `crm`, `work`, `inventory`, `billing`), as laid out in `ideas/002-architecture.md`:
  - `app.rs`, `routes/`, `config/`;
  - `http/handlers/`, `http/resources/`, `http/middleware/`;
  - `models/`, `enums/`, `policies/`, `actions/`, `support/`, `console/`.
- `src/http/handlers/spa.rs` serves Angular's `index.html` with the page config for every page URL.
- `src/http/openapi.rs` is the API description, with the PHP version's operation ids and schema names (`ideas/014`).
- `src/documents/` renders PDFs with Typst from the templates and fonts in `resources/documents/`, compiled in; the templates get their data as JSON, already formatted (`ideas/008`, `ideas/020`).
- `database/migrations/` holds Rust migrations with the PHP migrations' names. `database/seeders/` holds the seeders, `database/templates/` the industry template, and `database/php-schema.sql` the PHP version's schema, which the Rust one is checked against.
- `bin/` holds the scripts behind `make schema-diff` and `make import-php-data`.
- `lang/` holds the server's texts as JSON, compiled in: `sr-Cyrl/` and `en/`, converted from the PHP version's `lang/`, and `sr-Latn/validation.json`. The rest of Latin is derived from Cyrillic when the files load (`ideas/013`).
- `frontend/` is the Angular 22 app (PrimeNG, Tailwind, Transloco), copied from the PHP version. It talks to the backend only through `/api` (`ideas/005-api-contract-and-frontend.md`).
- `docker/`, `compose.yaml` and `Makefile` are the local environment (`ideas/004-local-environment.md`).
- Going live (`ideas/021`): `docker/release/` builds the package, `bin/deploy` installs and updates it on a server, `deploy/` has the systemd unit, Caddy site and sudoers line it needs, `docs/deployment.md` is the guide, and `docker/trial/` is a Debian 12 server to try packages on. The `app:` commands (install, check, backup, restore), `down` and `up` are in `src/console/operations.rs`.
- `tests/` holds the Rust feature tests:
  - `tests/permissions.rs` is the role-by-endpoint table;
  - `tests/common/` has the check of a response against its description.

  The Vitest specs sit next to the Angular code, and the Playwright specs are in `frontend/e2e/`.

## Commands

Everything runs in Docker; the host has no Rust. The app is at https://service-center-rust.localhost.

- Start or stop the stack: `make up`, `make down`. The `app` container rebuilds and restarts on every save in `src/`, `database/` or `lang/`; follow it with `make logs`.
- The app's console commands: `make app c="migrate"`, `make app c="route:list"`, `make fresh` (`migrate:fresh --seed`), `make demo` (sample clients and tools).
- The database: `make schema-diff` (the migrations' schema against the PHP version's), `make import-php-data` (replaces this app's data with the PHP database's, then `import:check` reads it back).
- The API types: `make api-diff` compares the Rust description with the PHP version's `api-schema.ts`, which stays until every operation is in Rust.
- Cargo: `make cargo c="add …"`, `make format` (`cargo fmt` and Prettier), `make lint` (`cargo clippy --all-targets`).
- Tests: `make test` (Rust and Vitest), `make test-rust c="name filter"`, `make test-js`, `make e2e` (Playwright against the running app).
- Angular: `make ng c="…"`, `make npm c="…"`.
- A package: `make release` (from the last commit) or `make release-worktree`, with `ARCH=x86_64` for another processor; `make trial p=release/<package>` starts the trial server with it (`docs/deployment.md`).

## Conventions

- **Check the installed framework's docs before using a Laravel Rust API.** Never guess from Laravel PHP or another Rust framework. `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints where the 0.2.0 docs are.
- **Keep the frontend contract.** The JSON (field names, wrappers, pagination, 422 errors, status codes) matches the PHP version. Changing the Angular app is the last resort, and it's recorded in `ideas/005`.
- **Database:** tables live in per-domain schemas (`crm.clients`), with foreign keys naming the schema and `timestamptz` set with raw SQL (`ideas/003-database-and-migrations.md`).
- **Money:** `laravel::numeric::Decimal`, never floats. Round with `support::decimal::round_half_up`.
- **Texts users see** (validation messages, errors) are in the user's language (`ideas/007-languages.md`), through `support::lang::t`. Documents are in the business's, through `documents::Format` (`ideas/020`).
  - Input structs add their rules in `ValidatesRequest::rules` with the helpers in `support::validation`, which attach Laravel's message in the request's language.
  - They name each field with `v::attribute`, and declare fields as `Option` with `v::required()`: the framework words a field that doesn't decode in English, before those rules run.
  - A rule added for a path inside a list or map (`accessories.0.serial_number`) needs `.nullable(path)` when the value may be `null`; only the struct's own `Option` fields are nullable by their type.
  - A field a `PUT` may leave out, keeping its value as PHP's `fill` did, is a `Sometimes`, unless it's sometimes required: a missing `Sometimes` skips `required` too, so that one stays an `Option` (`ideas/019`).
  - A check PHP made after its rules (`withValidator`) is a `v::refuse` rule on its field when PHP ran it whatever the rules said, or `invalid!` in the handler when PHP skipped it once a rule had failed (`ideas/017`).
- **Each area copies the clients' patterns** (`ideas/014`):
  - lists answer `Paginated<T>`, and check their query with `v::check_query`, so a bad value is a 422 as in PHP;
  - text sorts with `support::collation`;
  - archived rows are bound with `Bound<Active<T>>`;
  - policies check `User::has_permission`, and settings go through `SettingsPolicy::manage`;
  - each handler carries a `#[utoipa::path]` with the PHP operation id;
  - each resource gets `described!`, so `{"data": …}` and lists refer to it as Scramble did (`ideas/015`), and `WithRelations` marks records, in a list or alone, that Scramble typed as `X & Record<string, never>` (`ideas/016`, `ideas/018`);
  - settings lists use `actions::core::reorder` and `models::archivable`;
  - the permission table gains the area's rows.
- **Code style:**
  - Check sibling files and match their patterns.
  - Keep handlers lean and resource-oriented.
  - Write direct, idiomatic Rust without speculative layers.
  - Comment only a non-obvious why.
- **Tests:** HTTP feature tests with framework fakes, against the real test database. Every test starts from the installation's seed, as the PHP tests did; a test that seeds with other settings, such as another `APP_LOCALE`, uses `app::testing::without_seed()`.
- **Decisions:** record them in `ideas/`. New topics get a numbered record, a built phase gets an "As built" section, and answered questions move to Resolved in `questions.md`.

## Skills

Load the relevant skill under `.agents/skills/` when working in these areas:

- `writing-laravel-rust-apps`: finding the version-matched framework docs, where code lives, resource handlers, actions and Rust style.
- `database-and-models`: models, typed queries, relationships, forward-only migrations, the schema builder and factories.
- `validation-and-input`: request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks and custom rules.
- `auth-and-authorization`: sessions, the login page, `#[policy]` structs and permission checks.
- `queues-and-workflows`: queued jobs, workflows, events, listeners and scheduled tasks.
- `testing-laravel-rust-apps`: feature tests, database and factory setup, fakes, and testing jobs and scheduled code directly.
- `upgrading-laravel-rust`: upgrading `laravel-rust` to a new release with its bundled upgrade guide.
