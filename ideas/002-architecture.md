# 002: Architecture on Laravel Rust

- **Status:** Proposed. Exact version pins are accepted ([Q7](questions.md#q7-starting-on-a-beta-framework)). Phase 0 confirmed the stack and changed how `/api` is grouped ([update](#update-2026-12-08-phase-0)).
- **Date:** 2026-12-07
- **Related:** [001](001-the-port.md), [003](003-database-and-migrations.md), [004](004-local-environment.md), [005](005-api-contract-and-frontend.md), [006](006-auth-and-permissions.md), [007](007-languages.md), [008](008-documents-pdf.md), PHP log 002

## Decision (summary)

- **One repository, two apps,** as before: the Laravel Rust backend at the root, and the Angular SPA in `frontend/`.
- **The backend is one binary.** It serves the JSON API, the SPA shell and the PDFs, and it runs the console commands (`./service-center migrate`, `app:install`, `schedule:run`, …). Migrations, seeders, translations and document templates are compiled into it.
- **One origin** serves the page, the assets and the API, so auth stays a plain session cookie with no CORS ([006](006-auth-and-permissions.md)).
- **The backend is always the entry point.** Every URL that isn't the API, a document or a static file gets Angular's `index.html` with the JSON config injected ([below](#how-the-spa-is-served)).

## Stack

| Part | Choice | Notes |
|---|---|---|
| Language | Rust 1.99+, edition 2024 | pinned in `rust-toolchain.toml` |
| Framework | `laravel-rust` 0.2 (MIT), pinned exactly | beta; Axum and Tokio for HTTP, SQLx for the database, MiniJinja for HTML views |
| Cargo features | `default-features = false`, then `database-postgres` and `minijinja` | Inertia and its Vite setup aren't needed ([005](005-api-contract-and-frontend.md)) |
| Database | PostgreSQL 18 (15 minimum) | [003](003-database-and-migrations.md) |
| API description | `utoipa` | [005](005-api-contract-and-frontend.md#generated-types) |
| PDFs | `typst` + `typst-pdf` | [008](008-documents-pdf.md) |
| Decimal math | the framework's `Decimal` (`bigdecimal` inside), with our own rounding | [below](#money) |
| Frontend | Angular 22, PrimeNG 22, Tailwind 4, Transloco | unchanged from the PHP version |

Versions are recorded under an "Installed versions" update once Phase 0 scaffolds the project.

## Repository layout

```
service-center-rust/
├── Cargo.toml  Cargo.lock  rust-toolchain.toml  build.rs
├── src/
│   ├── main.rs  lib.rs  app.rs         the binary; module list; Application::configure()
│   ├── testing.rs                      the test application (refresh_database, seed)
│   ├── config/                         #[config::section] settings read from .env
│   ├── routes/
│   │   ├── web.rs                      the shell, documents, and the /api group
│   │   └── api/                        core.rs, crm.rs, work.rs, inventory.rs: the SPA's API by domain
│   ├── http/
│   │   ├── handlers/<domain>/          one module per resource, with its input structs
│   │   ├── resources/<domain>/         response structs: ClientResource, WorkOrderResource, …
│   │   └── middleware/                 ensure_user_is_active, set_language, security_headers, maintenance
│   ├── models/<domain>/                #[model] structs (crm::Client → crm.clients)
│   ├── enums/<domain>/                 Role, Permission, WorkStage, StatusColor, …
│   ├── policies/<domain>/              #[policy] per area
│   ├── actions/<domain>/               create_work_order, receive_stock, sync_order_stock, …
│   ├── documents/                      PDFs (Typst)
│   ├── support/                        money, decimal, search_text, serbian_latin, collation, lang, paginated
│   └── console/                        the schedule; install, check, backup, restore, api:export
├── database/
│   ├── migrations/                     Rust migrations, same names as the PHP ones
│   ├── seeders/                        #[seeder] functions
│   ├── templates/                      power-tool-service.json
│   └── php-schema.sql                  the PHP version's schema, for the comparison (until parity)
├── lang/                               sr-Cyrl/*.json, en/*.json ([007](007-languages.md))
├── resources/
│   ├── views/                          error and maintenance pages (MiniJinja)
│   ├── documents/                      Typst templates and the font
│   └── spa/index.html                  in a release package only
├── public/                             robots.txt; the built Angular files in a release package
├── storage/                            logs, backups, the maintenance flag, app files
├── tests/                              cargo test: one file per area, helpers in tests/support/
├── frontend/                           the Angular workspace, copied from the PHP version
├── docker/  compose.yaml  Makefile     [004](004-local-environment.md)
├── bin/deploy  docs/deployment.md      [010](010-hosting-and-deployment.md)
├── .env.example  .env.production.example
└── ideas/
```

**Cleaning up the Laravel Rust skeleton** (`laravel/rust`), as the PHP skeleton was cleaned up:

- **Its frontend goes:** `resources/js`, `resources/css`, `resources/views/app.html`, `package.json`, `package-lock.json`, `tsconfig.json`, `vite.config.ts`, the welcome page, and the `HandleInertiaRequests` middleware. Angular in `frontend/` stays the only JavaScript toolchain.
- **Cargo features we don't use go:** the skeleton turns on `redis` and `sqs`.
- **The skeleton's `CLAUDE.md`, `AGENTS.md` and `.agents/skills/`** are read before deciding.
  - The PHP project removed Laravel's because they only pushed a tool.
  - Laravel Rust is newer than what AI assistants were trained on, so instructions that document the framework itself may be worth keeping.
  - Your call when we get there.

## Code organization

PHP's folders by domain become Rust modules by domain. Each PHP class has an obvious Rust home:

| PHP | Rust |
|---|---|
| `app/Models/Crm/Client.php` | `src/models/crm/client.rs`: `#[model(table = "crm.clients")] pub struct Client` |
| `app/Http/Controllers/Crm/ClientController.php` | `src/http/handlers/crm/clients.rs`: `index`, `store`, `show`, `update`, `destroy` |
| `app/Http/Requests/Crm/ClientRequest.php` | an input struct in the same handler module (`#[laravel::input]` with `#[validate(…)]`) |
| `app/Http/Resources/Crm/ClientResource.php` | `src/http/resources/crm/client.rs`: `#[derive(Serialize, ToSchema)] pub struct ClientResource` |
| `app/Policies/Crm/ClientPolicy.php` | `src/policies/crm/client.rs`: `#[policy] impl ClientPolicy` |
| `app/Actions/Work/CreateWorkOrder.php` | `src/actions/work/create_work_order.rs`: an async function taking the transaction |
| `app/Enums/Work/WorkStage.php` | `src/enums/work/stage.rs`: `#[derive(Enum, ToSchema)]`, the same values |
| `app/Support/Money.php` | `src/support/money.rs` |
| `app/Console/Commands/BackupCommand.php` | `src/console/backup.rs`: `#[command("app:backup")]` |
| `routes/api/crm.php` | `src/routes/api/crm.rs` |
| `database/seeders/RoleSeeder.php` | `database/seeders/roles.rs`: `#[seeder] async fn roles()` |
| `lang/sr_Cyrl/crm.php` | `lang/sr-Cyrl/crm.json` |
| `app/Documents/Work/IntakeSlip.php` + Blade view | `src/documents/work/intake_slip.rs` + `resources/documents/work/intake-slip.typ` |

- **Response structs stay separate from models.** `#[model]` structs can be serialized directly, but the JSON is a contract with the frontend ([005](005-api-contract-and-frontend.md)). A `ClientResource` built from a `Client` keeps that contract explicit, carries the OpenAPI schema name, and can't leak a column added later.
- **Actions** take a transaction (`db::transaction(async |tx| …)`), so a handler composes them in one transaction, as `DB::transaction` did. Row locks use `lock_for_update()`; the stock ledger's `insert … on conflict … returning` is raw SQL through `db::query!`.
- **Route-model binding** loads `{client}` as a `Client`, and a missing record is a 404. Nested resources are scoped (`scope_bindings()`), so a work-order line from another work order is a 404, as before.

## How the SPA is served

The same design as the PHP version (PHP log 002, 004, 022):

```
GET https://service-center-rust.localhost/work-orders/42
  → nginx (dev) or the reverse proxy (production)
      /api/*, /documents/*, /up         → the backend's routes
      an existing file in public/       → served as a file (the built Angular assets in production)
      dev only: Angular dev assets, WS  → frontend:4200
      anything else                     → the backend's fallback route: spa::shell
                                            1. Angular's index.html: from SPA_DEV_SERVER in dev,
                                               from resources/spa/index.html in production
                                            2. <script id="app-config" type="application/json">…</script> before </head>
                                            3. Cache-Control: no-store
```

- **The fallback route** runs in the `web` group, so the session is there and the `XSRF-TOKEN` cookie is set on the first page load.
  - Laravel Rust only calls a fallback for a `GET` or `HEAD` that matches no route and no file in `public/`, which is what the shell needs.
  - The handler returns the page as `Html::raw(…)`.
- **`GET /login` is a real route** with the same shell handler, marked as the framework's login page (`#[laravel::auth::page(login)]`). Laravel Rust sends signed-out browsers to the login page's route, and a fallback has no route of its own. That's how a signed-out `/documents/…` request ends up on the SPA's sign-in page.
- **It refuses** two kinds of path, as the PHP route did:
  - `/api/…`: a fallback scoped to the `/api` prefix answers a JSON 404;
  - paths with a file extension, which get a plain 404 so a stale tab's request for a replaced script fails cleanly and the SPA's reload catches it.
- **`index.html` is read once at startup in production** and kept in memory. A deploy restarts the process, so it can't go stale. In dev it's fetched from the Angular dev server on each page load, with the framework's HTTP client.
- **The config is JSON with `<`, `>` and `&` escaped as `<`, `>`, `&`,** the equivalent of PHP's `JSON_HEX_TAG`, so a business name containing `</script>` can't close the tag.
  - `serde_json` doesn't do this by itself.
  - Laravel Rust's `view::js()` makes script-safe JSON, so it's used if its output suits a `type="application/json"` block; otherwise a small function.
  - Either way, a test feeds it `</script>`.
- **The config's content is unchanged** ([005](005-api-contract-and-frontend.md#the-spa-shell-and-the-page-config)).

## Money

PHP log 018's rules, in Rust:

- Amounts are `numeric(12,2)` and quantities `numeric(14,3)` in the database, read into a decimal type, never a float.
- **Out:** strings with exactly 2 or 3 decimals (`"12.50"`, `"2.500"`), as Laravel's `decimal:2` and `decimal:3` casts did.
- **In:** JSON numbers, parsed from their text without going through `f64`. Too many decimals is a validation error.
- **Rounding:** half away from zero, to the fening, as in the PHP version and Postgres's `round()`.
- **`support::money`** holds the business's VAT rate, both amounts of a typed price, and line totals, as `App\Support\Money` did. It's tested with the PHP version's cases, including the half-fening ones (PHP log 020).

**From Laravel Rust's source:**

- Its `Decimal` wraps `bigdecimal`.
- It's bound to Postgres `numeric` as text, written to JSON as a string, and read from a JSON string or number. The string output is what the contract needs.
- **Its `round()` rounds half to even,** a global compile-time setting in `bigdecimal`. So rounding goes through one helper, `support::decimal::round_half_up(value, places)`, never `round()`. Clippy's `disallowed_methods` setting bans `Decimal::round` in our code, so nobody uses it by accident.
- **Spike S6 checks that a JSON number such as `0.1` reaches us without passing through a float.** If it doesn't, requests read money fields as their raw JSON text first.

## What Laravel Rust doesn't provide

| Need | PHP version | Rust version |
|---|---|---|
| Roles and permissions | spatie/laravel-permission | our own enums, sync and checks, on the same tables ([006](006-auth-and-permissions.md#roles-and-permissions)) |
| Sign-in endpoints, sign-in throttle | Fortify | our handlers on the framework's session guard and `rate_limit` ([006](006-auth-and-permissions.md#signing-in)) |
| Translations, validation messages in Serbian | Laravel's `lang/`, laravel-lang | a small module of our own ([007](007-languages.md)) |
| API description, TypeScript types | Scramble | `utoipa`, then `openapi-typescript` as before ([005](005-api-contract-and-frontend.md#generated-types)) |
| PDFs | Dompdf | Typst ([008](008-documents-pdf.md)) |
| Soft deletes | `SoftDeletes` | the `deleted_at` column, with an `active()` condition on every query that should leave archived rows out. Laravel Rust has no global scopes, and route-model binding would load an archived row, so handlers that must not see one load it through `find_active`. Tests check that archived rows don't appear in lists and give 404. Unique rules get `.filter(col("deleted_at").is_null())` |
| Rounding half away from zero | brick/math | the framework's `Decimal` stores and parses; one helper of ours rounds ([above](#money)) |
| Maintenance mode | `artisan down`/`up` | a flag file and middleware ([006](006-auth-and-permissions.md#middleware)) |
| SMTP | Laravel's mailers | none: Resend or SES when email is needed ([questions](questions.md#deferred-and-to-confirm)) |
| Calling `pg_dump` | the `Process` facade | the framework's `process` module, which can be faked in tests |

## Consequences

- **More code of our own than in the PHP version:** sign-in, roles, translations and soft deletes were packages there. Each is small, and each is ported with its PHP tests.
- **Compile times replace PHP's instant reload.** The dev container is set up to keep rebuilds short ([004](004-local-environment.md#the-rust-dev-image)).
- **Mistakes the PHP version only found in tests,** such as a wrong type, a missing field or an unhandled enum value, are compile errors here.
- **A beta framework:** exact version pins, upgrades as their own steps, and the tests as the safety net ([questions](questions.md#q7-starting-on-a-beta-framework)).

## Update (2026-12-08): Phase 0

**Installed versions:**

| Part | Version |
|---|---|
| `laravel-rust` | `=0.2.0`, `default-features = false`, `database-postgres` + `minijinja`; skeleton from the `laravel/rust` tag `v0.2.0` |
| Rust | 1.100.1 (`rust-toolchain.toml`), edition 2024, `rust-version = "1.99"` |
| Tried in the spikes, added when their phase starts | utoipa 6.0.0; `typst-as-lib` 0.18.0 with Typst 0.15.1 and `typst-pdf` 0.15.1 |

**What changed from the plan above** (details in [011](011-roadmap.md#phase-0-as-built-2026-12-08)):

- **`/api` is in Laravel Rust's `api` group, with the session, cookie encryption and CSRF middleware added to that group,** rather than in the `web` group under an `/api` prefix.
  - Every `/api` answer is then JSON, whatever the request's `Accept` header, as in the PHP version.
  - The SPA shell's fallback stays in the `web` group.
- **The shell's fallback runs `PreventRequestForgery`,** because that's what sets the `XSRF-TOKEN` cookie on a page load.
- **`view::js()` isn't usable for the config block:** it returns a `JSON.parse(`…`)` expression for inline scripts. A small function escapes `<`, `>` and `&` in the JSON instead, and `tests/shell.rs` feeds it `</script>`.
- **No repository layout changes.** `src/support/decimal.rs` exists already; the rest of the tree fills in phase by phase.
