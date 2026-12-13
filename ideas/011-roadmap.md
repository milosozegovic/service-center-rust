# 011: Roadmap: starting, reaching parity, continuing

- **Status:** Accepted ([Q1](questions.md#q1-port-first-change-later), [Q2](questions.md#q2-the-php-repository-after-the-port), [Q7](questions.md#q7-starting-on-a-beta-framework)). Phase 0 done on 2026-12-08 ([As built](#phase-0-as-built-2026-12-08)), Phase 1 on 2026-12-09 ([As built](012-phase-1-the-database.md#as-built-2026-12-09)), Phase 2 on 2026-12-12 ([As built](013-phase-2-sign-in-and-languages.md#as-built-2026-12-12)), Phase 3 on 2026-12-12 ([As built](014-phase-3-clients-and-api-conventions.md#as-built-2026-12-12)), Phase 4 on 2026-12-12 ([As built](015-phase-4-tools-and-custom-fields.md#as-built-2026-12-12)), Phase 5 on 2026-12-12 ([As built](016-phase-5-work-orders.md#as-built-2026-12-12)), Phase 6 on 2026-12-12 ([As built](017-phase-6-settings-and-users.md#as-built-2026-12-12)), Phase 7 on 2026-12-12 ([As built](018-phase-7-inventory.md#as-built-2026-12-12)), Phase 8 on 2026-12-13 ([As built](019-phase-8-parts-and-labor.md#as-built-2026-12-13)), Phase 9 on 2026-12-13 ([As built](020-phase-9-intake-slip.md#as-built-2026-12-13)), Phase 10 on 2026-12-13 ([As built](021-phase-10-going-live.md#as-built-2026-12-13)); [parity](#parity) needs CI, the list of Pest tests, and the Fortify question.
- **Date:** 2026-12-07
- **Related:** [001](001-the-port.md) to [010](010-hosting-and-deployment.md), [questions](questions.md)

The port follows the order the PHP version was built in. Each area depends on the ones before it, and each PHP record already describes its area's scope, data, API and screens. Every phase works the way the PHP project did:

1. **Plan:** a short record for the phase, using the PHP record as the spec. It notes what's different in Rust and is agreed before building.
2. **Build.**
3. **Check:**
   - the phase's ported tests pass;
   - the API types show no unexpected diff;
   - the phase's Playwright flows pass;
   - a look in the browser, at 390 px too.
4. **As built:** an update to the record with what changed and what was checked.

"PHP sources" below are paths in the PHP repository. They're what to read and port in that phase.

## Phase 0: scaffold and spikes

The start, and the only phase that can stop the port. It answers the open framework questions with small experiments before any feature is ported.

**Scaffold:**

1. **The repository's base files:** `.gitignore`, `.editorconfig`, `README.md`. No license file: the repository is public, but all rights are reserved ([Q5](questions.md#q5-license-for-a-public-repository)).
2. **The Docker environment** from [004](004-local-environment.md): `compose.yaml`, `docker/`, the `Makefile`, `.env.example`, certificates.
3. **`laravel new service-center-rust --rust`,** run in the `app` container, then cleaned up the way the PHP skeleton was:
   - Inertia, React, Vite and the skeleton's `package.json` go (`default-features = false`, then `database-postgres` and `minijinja` only);
   - the example pages go.
4. **`laravel-rust` pinned to an exact version** (`=0.2.x`), the toolchain pinned in `rust-toolchain.toml`, `Cargo.lock` committed.
5. **The Angular app copied in** from the PHP repository at `dd0b4df`, as it is ([005](005-api-contract-and-frontend.md#copying-the-frontend)).

**Spikes.** Each is a throwaway branch or test with a yes/no answer, recorded in a Phase 0 "As built" section.

Laravel Rust's source (`laravel/rust-framework` at `73866f4`, read on 2026-12-07) already answers most of them on paper. The spikes run them for real.

| # | Question | What the source says | Fallback if the answer is no |
|---|---|---|---|
| S1 | Do models, the schema builder and the query builder work with tables in other schemas (`crm.clients`)? | yes: names are split and each part quoted; `references("crm.clients")` instead of `constrained()`; `search_path` still needed for `migrate:fresh` | unqualified names with `search_path` ([003](003-database-and-migrations.md#tables-in-schemas)) |
| S2 | Can migrations create `timestamptz` columns, and do `Timestamp` fields read them? | no builder type, so raw SQL; reading works | none needed |
| S3 | Does `hash::check` accept a `$2y$` bcrypt hash made by the PHP app? | yes, as it is | none needed |
| S4 | Session, CSRF and remember-me for JSON calls from Angular: `XSRF-TOKEN` readable by the SPA, `X-XSRF-TOKEN` accepted, 401/403/404/419/422 answered as JSON under `/api` | yes, in the `web` group, with Angular's default headers | own middleware for whichever piece is missing |
| S5 | Validation messages in the user's language ([007](007-languages.md)) | no translations; but messages and labels can be set at runtime | our own validation step that produces Laravel's 422 shape |
| S6 | Money: `Decimal` parsed exactly from JSON numbers, sent as strings, rounded half away from zero | strings yes; `round()` is half-even, so our own helper; number parsing to check | read money fields from the raw JSON text |
| S7 | `utoipa` (or another generator) produces an OpenAPI document with the PHP version's operation ids and schema names, from Laravel Rust handlers | not the framework's concern; to try | hand-written schema file checked against responses in tests |
| S8 | A Cyrillic PDF from a Typst template, rendered inside the binary ([008](008-documents-pdf.md)) | not the framework's concern; to try | `printpdf`/`genpdf`, or a headless-Chrome service |
| S9 | Sorting with `COLLATE "sr-Cyrl-x-icu"` and Serbian search through the query builder | yes, with `db::raw!` in `order_by` | raw SQL for those queries |
| S10 | Rebuild time after a one-line change in the container; release build time and binary size; a `musl` build | to measure | see [004](004-local-environment.md#the-rust-dev-image) and [010](010-hosting-and-deployment.md#the-package) |
| S11 | The SPA shell: fetching `index.html` from `frontend:4200` in dev, injecting the config, serving it from the fallback route while `public/` files and `/api` keep working | yes: the fallback, `Html::raw`, the framework's HTTP client | own handler with `reqwest` |

**Done when:** every spike has an answer and a chosen path, the stack runs, and the copied Angular app loads its login page from the Rust backend. If a spike has no acceptable fallback, the decision to go on is yours.

### Phase 0: As built (2026-12-08)

**Done.** Every spike answered yes, none needed its fallback, the stack runs, and the Angular app loads its sign-in page from the Rust backend.

**The scaffold, and where it differs from the plan above:**

- **The skeleton came from the `laravel/rust` repository's `v0.2.0` tag (`46f2828`), not from `laravel new`.**
  - The CLI (0.5.2) downloads the skeleton's `0.x` branch. That branch has moved past the released crate, and its users migration already needs unreleased framework changes. The tag matches `laravel-rust` 0.2.0 exactly.
  - `laravel new` also installs and compiles the Inertia frontend that gets deleted anyway.
- **No `laravel` CLI in the dev image.**
  - The app's own commands run as `cargo run -- <command>`; `make app c="migrate:status"` wraps it.
  - `laravel dev` starts Vite, which this project doesn't use.
- **Rust 1.100.1, the current stable, rather than 1.99,** in both `rust-toolchain.toml` and the image tag.
- **`/api` stays in Laravel Rust's `api` group, with `EncryptCookies`, `StartSession` and `PreventRequestForgery` added to that group** (`src/app.rs`).
  - It's the equivalent of Sanctum's stateful API: the session cookie and CSRF, and JSON for every answer, whatever the `Accept` header says.
  - It replaces the plan's "the web group with an `/api` prefix", where a browser-style request would get HTML errors.
- **The shell's fallback keeps `PreventRequestForgery`.** The skeleton excluded it from its fallback, but that middleware is what sets the `XSRF-TOKEN` cookie on a page load.
- **Kept from the skeleton:**
  - the users/sessions, cache and jobs migrations;
  - the `User` model, its factory, and the seeder (until Phase 1 and 2 replace them);
  - `.cargo/config.toml`, `build.rs`, `rustfmt.toml`, `src/testing.rs`.
- **Removed:**
  - the frontend and Inertia;
  - the welcome page and the examples (`inspire`, the example event, listener and channel);
  - the `redis` and `sqs` features;
  - the skeleton's license, README and CI workflow.
- **The skeleton's `CLAUDE.md`, `AGENTS.md` and `.agents/skills/`** were held back, then kept in an adapted form ([Q8](questions.md#q8-the-skeletons-agent-instructions)).
- The Docker details are in [004](004-local-environment.md#as-built-2026-12-08), and the frontend changes are in [005](005-api-contract-and-frontend.md#as-built-2026-12-08).

**The spikes.** They ran as a temporary migration (a `spike` schema), temporary `/api/phase0/*` routes and a `tests/phase0.rs`, all removed afterwards. The answers:

| # | Answer | Chosen path, and what to remember |
|---|---|---|
| S1 | **Yes.** Models, `create!`, `filter`, raw queries and the schema builder all work with `spike.owners`/`spike.tools`. `references("spike.owners")` gives a qualified foreign key. | **The search path is required.** Without it, the test databases' rebuild left the schema behind, and the migration then failed with "relation already exists". `src/config/database.rs` now sets `SET search_path TO public, core, crm, work, inventory, billing` on every connection. Migrations write `CREATE SCHEMA IF NOT EXISTS` ([003](003-database-and-migrations.md#as-built-2026-12-08)) |
| S2 | **Yes.** `ALTER COLUMN … TYPE timestamptz` after `create`, and a `Timestamp` field reads and writes it exactly (checked with a `+01:00` input). | Raw SQL in migrations, as planned |
| S3 | **Yes.** A `$2y$12$` hash made by PHP's `password_hash()` verifies with `hash::check`, and a wrong password is refused. | None needed |
| S4 | **Yes**, through nginx with a cookie jar, as Angular does it: `GET /api/csrf-cookie` 204 sets `XSRF-TOKEN` and the session; a `POST` without the token gets 419 `{"message":"CSRF token mismatch."}`, and with the decoded cookie in `X-XSRF-TOKEN` it gets 200; 401 `{"message":"Unauthenticated."}`, 403, 404 and 422 are JSON, even for `Accept: text/html`; signing in with remember sets `remember_web`, which alone signs the user back in. | The stateful `api` group above. JSON texts differ from Laravel PHP in places (403 is "Forbidden"); Phase 2 and 3 compare them with the PHP version's |
| S5 | **Yes, with option a** of [007](007-languages.md#as-built-2026-12-08). Rules added in `ValidatesRequest::rules` take runtime messages and labels (`Rule::required().message(..)`, `rules.label(..)`), and a renderer for `InvalidInput` (it exposes `errors()`) rebuilds the `message` with "(и још N грешака)". | Option a. Length rules count characters, not bytes |
| S6 | **Yes.** JSON numbers reach `Decimal` through `f64`'s shortest text, which is exact up to 15 significant digits: `0.1`, `9999999999.99` and `99999999999.999` arrive as written, and `12.345` keeps its 3 decimals for validation to refuse. Output is a string. `round()` is half-even, as expected. | `support::decimal::round_half_up`, with its tests (kept). The clippy ban on `Decimal::round` comes with the money code in Phase 7 |
| S7 | **Yes.** utoipa 6.0 on a plain function gives `operations['clients.store']`, the `ClientRequest` body, the `{ data: … }` wrapper, the `ClientType` enum, money as `string`, `created_at` as `date-time`, and a `ValidationException` response component, through `openapi-typescript` as before. | utoipa. Phase 3 fixes three differences from the PHP types: `Option` fields come out optional (`email?:`), properties are sorted (utoipa's `preserve_order` feature), and a generic `Data<T>` inlines `T` instead of referencing it |
| S8 | **Yes.** `typst-as-lib` 0.18 (Typst 0.15.1) and `typst-pdf` 0.15.1 render an A4 page with Cyrillic and Latin text, a table and bold headings, from JSON data, in about 40 ms. The PDF is 30 KB with selectable text. Typst adds about 40 seconds to a clean build. | Typst ([008](008-documents-pdf.md#as-built-2026-12-08)) |
| S9 | **Yes.** `order_by(db::raw!(r#"name COLLATE "sr-Cyrl-x-icu""#))` sorts Ана, Ђорђе, Жарко, Љиљана, Чедомир, Џон in Serbian order. | As planned |
| S10 | **Yes.** Clean dev build: 42 s. A one-line change is running again in about 1.3 s of compiling. Release build: 74 s and 27 MB. A static `musl` build (`aarch64`) works too: 71 s and 26 MB stripped, with only `musl-tools` and the target added. | `musl` is the release default ([010](010-hosting-and-deployment.md#as-built-2026-12-08)). Building for an `x86_64` server from an ARM Mac is still to settle in Phase 10 |
| S11 | **Yes.** In dev the shell fetches `index.html` from `frontend:4200`, injects the config and sends `no-store`. `/login` is its own route, marked as the login page. Paths with an extension get a 404, `/api/*` gets JSON 404s, and `public/` files are served as files. In headless Chrome, `/work-orders/42` ends on the Cyrillic sign-in page, with both cookies and no console errors. | `src/http/handlers/spa.rs`, kept |

**What was checked:**

- `make test-rust`: the shell tests (`tests/shell.rs`: the config, `/login`, `</script>` escaped, a missing file, JSON 404 under `/api`, the CSRF route) and the decimal tests.
- `make test-js`: 40 Vitest tests.
- `cargo fmt` and `cargo clippy --all-targets`, with no warnings.
- Through nginx with curl, and in headless Chrome from the Playwright image (screenshot kept out of the repository).

**Noted for later:**

- **The framework registers `GET|POST /_workflow/resume`** for its durable workflows. Reviewed in Phase 2: it can't be turned off, and it refuses any URL not signed with `APP_KEY`, which the app never signs ([013](013-phase-2-sign-in-and-languages.md#as-built-2026-12-12)).
- **The `0.x` branch has moved a long way since 0.2.0** (475 files in the framework). An upgrade is likely during the port; per [Q7](questions.md#q7-starting-on-a-beta-framework), it's its own step.

## Phase 1: the database

The whole schema and the installation's seed, before any feature. Every later phase then works on real tables ([003](003-database-and-migrations.md)). The plan: [012](012-phase-1-the-database.md). **Done on 2026-12-09** ([As built](012-phase-1-the-database.md#as-built-2026-12-09)), apart from the demo's work orders and stock, which Phases 5 and 7 add.

- **PHP sources:**
  - `database/migrations/*`;
  - `database/seeders/*` and `database/templates/power-tool-service.php`;
  - `app/Enums/*`;
  - `app/Actions/Core/SyncRolePermissions.php`;
  - the `$casts` and table names in `app/Models/*`.
- **Builds:**
  - the migrations, one per PHP migration;
  - the models with their relationships (no handlers yet);
  - the enums;
  - the seeders: roles, default user, location, units, the template; then the demo seeders;
  - `make schema-diff` and `make import-php-data`.
- **Done when:**
  - `make schema-diff` reports only the expected framework-table differences;
  - a fresh install's seed matches the PHP version's row for row;
  - the PHP dev database's data imports and reads back through the models.

## Phase 2: the shell, sign-in and languages

The plan: [013](013-phase-2-sign-in-and-languages.md). **Done on 2026-12-12** ([As built](013-phase-2-sign-in-and-languages.md#as-built-2026-12-12)). The Playwright specs that need later phases' endpoints moved to those phases.

- **PHP sources:**
  - `SpaController`, `UserLanguageController`, `UserResource`;
  - `FortifyServiceProvider` and `Actions/Fortify/*`;
  - `Http/Middleware/*`;
  - `Enums/Core/Language`, `Support/SerbianLatin`;
  - `lang/` and `config/fortify.php`;
  - `bootstrap/app.php`'s middleware and exception settings.
- **Builds:**
  - the shell with the injected config;
  - `POST /api/login` and `/api/logout`, `GET /api/user`, `PUT /api/user/password`, `PUT /api/user/language`;
  - the CSRF-cookie route;
  - `EnsureUserIsActive`, `SetLanguage`, security headers;
  - JSON errors for `/api`;
  - the translation module and the Latin conversion ([007](007-languages.md)).
- **Frontend:** the changes listed in [005](005-api-contract-and-frontend.md#what-changes-in-the-angular-app).
- **Done when:**
  - `auth.setup.ts` and the `sign-in` spec's "a wrong password is refused" pass, and a browser check covers the rest, at 390 px too (the other specs need later phases' endpoints);
  - the auth and shell tests are ported;
  - a user imported from the PHP database signs in with their old password.

## Phase 3: clients, permissions and the API conventions

The first area, which sets the patterns every later one copies, as it did in the PHP version (PHP log 014).
The plan: [014](014-phase-3-clients-and-api-conventions.md). **Done on 2026-12-12** ([As built](014-phase-3-clients-and-api-conventions.md#as-built-2026-12-12)). The types are compared with `make api-diff` until parity, when `make api-types` regenerates them.

- **PHP sources:**
  - `ClientController`, `ClientRequest`, `ClientResource`, `ClientPolicy`;
  - `Models/Crm/Client`, `Support/SearchText`, `Support/Collation`;
  - `Enums/Core/Permission` and `Role`;
  - `tests/Feature/Crm/ClientTest.php`, `PermissionsTest.php`.
- **Builds:**
  - the shared pieces: the paginated list response, `sort` parsing, `search`, archiving, the 422 messages, policies from permissions;
  - the permission test table;
  - `make api-types` from the Rust code, with the clients' operations;
  - the clients API.
- **Done when:**
  - the generated types for clients match the PHP ones;
  - the client tests and their permission rows pass;
  - the client screens work unchanged.

## Phase 4: tools (assets), tool types and custom fields

The plan: [015](015-phase-4-tools-and-custom-fields.md). **Done on 2026-12-12** ([As built](015-phase-4-tools-and-custom-fields.md#as-built-2026-12-12)), with the tool type and field settings, which brought `Reorder` and `Archivable` forward from Phase 6.

- **PHP sources:**
  - `AssetController`, `AssetTypeController`, `AssetFieldController` and their requests and resources;
  - `AssetPolicy`;
  - `Models/Crm/*`, `Models/Core/CustomField`, `Actions/Crm/ReindexAssets`, `Rules/UniqueName`;
  - PHP log 015.
- **Done when:** the asset tests pass, including custom-field validation, dropped keys, owner changes and search by owner, and the tool screens and drawers work.

## Phase 5: work orders, part 1

The plan: [016](016-phase-5-work-orders.md). **Done on 2026-12-12** ([As built](016-phase-5-work-orders.md#as-built-2026-12-12)), with `Money` and the stock ledger from Phase 7 and `SyncOrderStock` from Phase 8 brought forward; the `intake` spec, which prints the slip on the way, counts in Phase 9.

- **PHP sources:**
  - `WorkOrderController`, `ChangeWorkOrderStatusController`, `WorkOrderStatusController`, `WorkOrderAssigneeController`, `WorkOrderSummaryController`;
  - `Actions/Work/CreateWorkOrder`, `NextWorkOrderNumber`, `ChangeWorkOrderStatus`;
  - `Models/Work/*`, `Models/Core/Setting`, `Location`;
  - the work orders of `database/seeders/DemoSeeder.php`, which Phase 1 left out ([012](012-phase-1-the-database.md#as-built-2026-12-09));
  - PHP log 016.
- **Done when:**
  - the numbering tests pass: concurrency through the locked settings row, yearly numbers, taken numbers skipped;
  - the work-order and status-history tests pass;
  - the `intake` Playwright spec passes, up to the status change;
  - the dashboard shows real data.

## Phase 6: settings and users

The plan: [017](017-phase-6-settings-and-users.md). **Done on 2026-12-12** ([As built](017-phase-6-settings-and-users.md#as-built-2026-12-12)), with `RepriceItems` brought forward from Phase 7. The `technician` spec, which creates an item and receives stock, counts in Phase 7.

- **PHP sources:**
  - `BusinessProfileController`, `LocationController`, `UserController`, `WorkOrderNumberingController`;
  - the settings parts of the status controller; those of the tool type and field controllers, with `Reorder` and `Archivable`, came in Phase 4 ([015](015-phase-4-tools-and-custom-fields.md));
  - the `manage-settings` and `manage-users` gates;
  - PHP log 017.
- **Done when:**
  - the settings tests pass: the last active owner, location and `received` status, your own account, and sessions ending on deactivation or a new password;
  - the `technician` Playwright spec passes, and so do the `sign-in` and `language` specs, which create their users with `POST /api/users` ([013](013-phase-2-sign-in-and-languages.md)).

## Phase 7: inventory, part 1

The plan: [018](018-phase-7-inventory.md). **Done on 2026-12-12** ([As built](018-phase-7-inventory.md#as-built-2026-12-12)), with `MarkArrivedParts` and what open work orders reserve brought forward from Phase 8.

- **PHP sources:**
  - `Item*`, `Receipt*`, `Supplier*`, `Unit*` and `StockAdjustment*` controllers, requests and resources;
  - `Actions/Inventory/*` (the ledger's `RecordStockMovement` came in Phase 5, `RepriceItems` in Phase 6), `Support/Decimal`; `Support/Money` came in Phase 5 ([016](016-phase-5-work-orders.md));
  - `Models/Inventory/*`, `Models/Concerns/AddedByName`;
  - `database/seeders/InventoryDemoSeeder.php`, which Phase 1 left out ([012](012-phase-1-the-database.md#as-built-2026-12-09));
  - PHP log 018.
- **Done when:**
  - the inventory tests pass: the ledger with `insert … on conflict … returning`, counts locking the balance row, repricing, the part number rules;
  - the `receipt` and `technician` Playwright specs pass, and the `phone` spec, once every page it opens lists real rows ([013](013-phase-2-sign-in-and-languages.md), [017](017-phase-6-settings-and-users.md)).

## Phase 8: parts and labor on work orders

The plan: [019](019-phase-8-parts-and-labor.md). **Done on 2026-12-13** ([As built](019-phase-8-parts-and-labor.md#as-built-2026-12-13)). The `intake` spec now stops only at the slip's PDF, Phase 9's.

- **PHP sources:**
  - `WorkOrderLineController`, `WorkOrderDiagnosticFeeController`, `DiagnosticFeeController`;
  - `SyncOrderStock` came in Phase 5 ([016](016-phase-5-work-orders.md)), and `MarkArrivedParts` in Phase 7 ([018](018-phase-7-inventory.md));
  - PHP log 019.
- **Done when:**
  - the lines, stock, ordered-parts and diagnostic-fee tests pass;
  - the `parts` Playwright spec passes.

## Phase 9: the intake slip

The plan: [020](020-phase-9-intake-slip.md). **Done on 2026-12-13** ([As built](020-phase-9-intake-slip.md#as-built-2026-12-13)). All 13 Playwright tests pass. Five of Fortify's operations, which no screen calls, are left for the email provider ([questions](questions.md)).

- **PHP sources:**
  - `Documents/*`, `IntakeSlipController`, `IntakeSlipSettingsController`;
  - `resources/views/documents/*`, `lang/*/documents.php`;
  - PHP log 021.
- **Builds:** the PDF with Typst ([008](008-documents-pdf.md)) at `/documents/work-orders/{id}/intake-slip`, and the terms setting.
- **Done when:**
  - the slip tests pass: its content, the business's language whoever prints it, Latin labels;
  - the PDF checks out by eye against the PHP one;
  - the `intake` spec passes, with its PDF step ([016](016-phase-5-work-orders.md)).

## Phase 10: going live

The plan: [021](021-phase-10-going-live.md). **Done on 2026-12-13** ([As built](021-phase-10-going-live.md#as-built-2026-12-13)), with a trial installation on Debian 12 with systemd, PostgreSQL 15 and Caddy, in a container (`docker/trial/`). The real server and domain are the go-live's decisions.

- **PHP sources:**
  - `Console/Commands/*`, `Support/HostCheck`, `routes/console.php`;
  - `docker/release/*`, `bin/deploy`, `docs/deployment.md`;
  - `.env.production.example`, `resources/views/errors/*`;
  - PHP log 022.
- **Builds:** everything in [010](010-hosting-and-deployment.md):
  - the package;
  - `app:install`, `app:check`, `app:backup`, `app:restore`;
  - the schedule, `bin/deploy`;
  - the production settings;
  - the guide.
- **Done when:** a trial installation on the chosen kind of host works:
  - the first installation;
  - the Playwright suite against it;
  - an update with a tab left open;
  - a failed migration, and going back with `app:restore`;
  - cron and a backup.

## Parity

Reached when:

- all 13 Playwright tests pass against the Rust backend in CI;
- every Pest test is ported or listed as dropped with a reason;
- the generated API types match the PHP version's, apart from changes recorded in [005](005-api-contract-and-frontend.md);
- the schema check passes;
- a trial installation works.

From then on, the PHP repository is kept only for reference ([Q2](questions.md#q2-the-php-repository-after-the-port)), and the schema check against it is retired.

## After parity

The PHP log's deferred list becomes this project's backlog, roughly in the order the business needs it:

1. **Invoicing** (the `billing` schema): invoices and estimates from work orders and direct sales, gap-free yearly numbers, VAT per line, PDFs with the business's details. Needs the pilot's accountant (PHP log 006).
2. **Email:** a provider (Resend or SES, since Laravel Rust has no SMTP), then the password reset screens and invitations, and the support account.
3. **Work-order details:** a client's work orders on the client page, and technicians limited to assigned or open work orders.
4. **Locations:** limiting users to some locations, transfers between locations, and a location filter on the work-order list.
5. **Inventory:** sales without a work order, the stock-value report, a minimum stock level, a settings screen for units and categories, restoring archived items.
6. **Onboarding:** Excel import and export for clients and items.
7. **The second business type:** the car service template, and custom fields on work orders.
8. **Operations:** off-server backups, monitoring, a Content-Security-Policy, error tracking, telling open tabs a new version is out.
9. **Smaller items** from the PHP log: restoring archived clients, a duplicate warning, PrimeNG's own texts translated, a trigram index once there are many clients.
10. **From the port:**
    - custom-field labels in validation messages in the user's script, where PHP used them as stored ([015](015-phase-4-tools-and-custom-fields.md));
    - correcting Scramble's mistakes in the API description, with `api.ts` ([014](014-phase-3-clients-and-api-conventions.md#as-built-2026-12-12)).

Each gets its own numbered record, written and agreed before it's built, as before.
