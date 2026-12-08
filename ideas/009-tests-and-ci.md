# 009: Tests and CI

- **Status:** Proposed
- **Date:** 2026-12-07
- **Related:** [001](001-the-port.md), [003](003-database-and-migrations.md), [005](005-api-contract-and-frontend.md), [011](011-roadmap.md), PHP log 020

The PHP version ended with 456 Pest tests, 40 Vitest tests and 13 Playwright tests, all in CI. Here they do two jobs: they keep the Rust version working, and they show it does what the PHP version did.

## Three suites

| Suite | PHP version | Rust version |
|---|---|---|
| Backend | Pest 4 against Postgres (`service_center_testing`) | `cargo test` with Laravel Rust's test client (`#[laravel::test]`), against the same kind of database |
| Frontend logic | Vitest | **unchanged**: the specs come with the Angular app |
| Browser | Playwright, 13 tests | **unchanged**: the same specs, pointed at `https://service-center-rust.localhost` |

## Backend tests

- **Laravel Rust's testing tools** cover what Pest did:
  - `app.get/post/put/delete` with `.json(...)` and `.acting_as(&user)`;
  - `assert_status`, `assert_invalid(&["field"])`, `assert_json_path`;
  - database assertions;
  - `refresh_database()`, where each test runs in a transaction that's rolled back;
  - factories (`#[factory(Client)]`), seeding in tests, and time travel.
- **The database** is `service_center_testing` on the dev Postgres. Laravel Rust makes a numbered copy per parallel test process. Each test starts from the installation's seed, as in the PHP version: the roles, the owner `admin`, the location, units and the template.
- **Helpers,** the same as `tests/Pest.php`, in `tests/support/`:
  - `owner()`, `sign_in(role)`, `main_location()`, `second_location()`, `vat_payer()`;
  - `item()`, `receive()`, `stock_of()`;
  - `work_order()`, `status_in()`, `labor_line()`, `add_part()`, `move_to()`.
- **Requests look like the SPA's:** they're JSON, they go through the `/api` group with the session, and CSRF is on where the test client allows it.

**The Pest suite is the checklist.** Each phase of the [roadmap](011-roadmap.md) ports the Pest files for its area:

| PHP tests | Rust tests (`tests/`) | Phase |
|---|---|---|
| `Unit/MoneyTest`, `Unit/SearchTextTest` | `support_money.rs`, `support_search_text.rs` (unit tests can also sit next to the code) | 2–3 |
| `Feature/Auth/*`, `SpaShellTest` | `auth.rs`, `shell.rs` | 2 |
| `PermissionsTest` (5 roles × 45 endpoints) | `permissions.rs`, one table driving every case | 3, then each phase adds its rows |
| `Feature/Crm/*` | `clients.rs`, `assets.rs` | 3–4 |
| `Feature/Work/WorkOrderTest`, `NumberingTest` | `work_orders.rs`, `numbering.rs` | 5 |
| `Feature/Settings/*` | `settings_*.rs` | 6 |
| `Feature/Inventory/*` | `items.rs`, `receipts.rs`, `adjustments.rs`, `reprice.rs` | 7 |
| `Feature/Work/LinesTest`, `StockTest`, `OrderedPartsTest`, `DiagnosticFeeTest` | the same names | 8 |
| `Feature/Work/IntakeSlipTest` | `intake_slip.rs` | 9 |
| `Feature/Operations/*` | `operations_*.rs` | 10 |

- A Pest test either becomes a Rust test or is listed in the phase's "As built" with the reason it was dropped, for example because it tested something of Laravel's own.
- **The edge cases come along:** the half-fening roundings (0,50 → 0,59, 1,50 → 1,76, 2,5 × 0,33), search across scripts, taken numbers being skipped, the last owner and last location rules.
- **A test of our own tests:** as in the PHP version, the first time a rule is ported, break it on purpose once and watch a test fail.

## Frontend and browser tests

- **Vitest runs as before** (`ng test`, 40 tests), plus specs for whatever the port changes in the Angular app, such as the CSRF retry ([005](005-api-contract-and-frontend.md)).
- **Playwright is the parity gate.**
  - The 13 tests are copied with the frontend and run unchanged, apart from the base URL.
  - Each phase ends with the Playwright flows for its area passing against the Rust backend.
  - Parity is reached when all 13 pass, and they stay in CI from then on.
  - While the port is underway, the same suite can be run against the PHP stack too, to tell a Rust bug from an old behavior.
- **Their data** is made through the API with unique names, as before, and stays in the dev database.

## Static checks

- **`cargo fmt --check`** and **Prettier** (`--check`), run by `make format` locally.
- **`cargo clippy -- -D warnings`.** The PHP version left out static analysis (Larastan), but Clippy is part of the Rust toolchain and catches real mistakes cheaply.
- **The API types are up to date:** regenerating them gives no diff ([005](005-api-contract-and-frontend.md#generated-types)).
- **The schema matches the PHP one** ([003](003-database-and-migrations.md#checking-the-schema)). This runs in CI until parity, as a comparison with a checked-in copy of the PHP schema. After parity the schema is allowed to move on.

## CI: GitHub Actions

`.github/workflows/ci.yml`, on every push and pull request:

| Job | Runs |
|---|---|
| backend | the pinned Rust toolchain, with a cache for `~/.cargo` and `target/`; `cargo fmt --check`; `cargo clippy`; `cargo test` against a Postgres 18 service |
| frontend | Node 24; Prettier `--check`; Vitest; `ng build` |
| e2e | the release build of the binary plus the production Angular build, with a fresh database, the API types and schema checks, and Playwright on Chromium; the report is kept when a test fails |

- Rust builds are slow on a cold cache, so the cache matters. The e2e job reuses the backend job's build where it can.
- The repository is public, so Actions minutes don't run out. No secrets are needed: the PrimeUI banner doesn't affect the tests (PHP log 020).
