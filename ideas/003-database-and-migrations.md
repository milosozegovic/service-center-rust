# 003: The same database: schemas, migrations, seeders, importing the PHP data

- **Status:** Accepted. Reusing the database as the same schema in a new database, with the data copied in on demand, is accepted ([Q3](questions.md#q3-reuse-the-existing-database-what-exactly)). Phase 0 confirmed tables in schemas, `timestamptz` and the collation ([As built](#as-built-2026-12-08)). Phase 1 built it, with the same schema byte for byte ([update](#update-2026-12-09-phase-1)).
- **Date:** 2026-12-07
- **Related:** [001](001-the-port.md), [002](002-architecture.md), [004](004-local-environment.md), [011](011-roadmap.md#phase-1-the-database), PHP log 003, 012, 014–019

## Decision

**The Rust migrations build the PHP version's final schema, unchanged:** PostgreSQL, one database per installation (`service_center`), and the same five domain schemas (`core`, `crm`, `work`, `inventory`, `billing`). Inside them, the same tables, columns, types, defaults, constraints and indexes, down to the index names. Users stay in `public.users`.

- The data conventions carry over as they are (PHP log 003, 018):
  - `bigint` identity keys;
  - `numeric(12,2)` amounts and `numeric(14,3)` quantities;
  - `timestamptz` for the domain tables' times;
  - `jsonb` custom fields;
  - soft deletes (`deleted_at`) on clients, tools and items;
  - `archived_at` on configuration;
  - the stock ledger with balances.
- **Only the framework's own tables differ,** because each framework owns its layout:

  | PHP table (`public`) | Rust |
  |---|---|
  | `migrations` | Laravel Rust's own, with the same columns |
  | `sessions` | Laravel Rust's layout (`last_activity` is a timestamp) |
  | `cache`, `cache_locks` | Laravel Rust's cache tables |
  | `jobs`, `job_batches`, `failed_jobs` | Laravel Rust's queue tables (adds `job_batch_jobs`) |
  | `password_reset_tokens` | not needed: Laravel Rust keeps reset tokens in the cache |
  | `personal_access_tokens` | not needed: it only existed for Sanctum |

- **Spatie's permission tables stay as they are** (`core.roles`, `core.permissions`, `core.role_has_permissions`, `core.model_has_roles`, `core.model_has_permissions`), even though no package reads them any more ([006](006-auth-and-permissions.md#roles-and-permissions)). The same goes for `users.email_verified_at`, which nothing uses yet. Keeping the schema identical is worth more during the port than tidiness, and both can be simplified after parity as deliberate migrations.

Why not take the chance to redesign: an identical schema lets the PHP data move across with a plain dump, lets either backend run against the same database, and makes "is this table right?" a diff rather than a judgment. The schema was designed carefully over 22 records, and nothing in it is PHP-specific apart from spatie's `model_type` column.

## Tables in schemas

**The rule stays the PHP version's:** domain tables are always schema-qualified in code (`crm.clients`), never found through `search_path` (PHP log 003).

**What Laravel Rust's source shows** (`laravel/rust-framework` at `73866f4`, read on 2026-12-07; spike S1 confirms it by running):

- **Qualified names work.** A table name is split on the `.` and each part quoted (`"crm"."clients"`), in models (`#[model(table = "crm.clients")]`), the query builder (`db::table("crm.clients")`) and the schema builder (`tx.schema().create("crm.clients", …)`, with tests for it in the framework).
- **Foreign keys need the table spelled out.** `constrained()` guesses `clients` without a schema, so it's `.references("crm.clients")`.
- **Default names come out as in the PHP version:**
  - index and constraint names from the dotted name with `_` (`crm_clients_…_index`, `…_foreign`, `…_unique`);
  - the primary key `clients_pkey`;
  - the sequence `crm.clients_id_seq`.
- **`migrate:fresh` and the test database's rebuild only drop what's in the schemas on the `search_path`,** like PHP Laravel's `db:wipe`. So every connection still gets `SET search_path TO public, core, crm, work, inventory, billing`, through `ConnectionConfig::initialize(…)` or the `options` parameter of `DATABASE_URL`, with `public` first as before.
- **The `migrations` table isn't qualified,** so it lands in the first schema on the path, which is `public`.
- **There's no helper for creating a schema,** and schemas are never dropped. The first domain migration runs `CREATE SCHEMA IF NOT EXISTS` for the five, as the PHP one did.

If running it disagrees with the source, the fallback is unqualified names with the `search_path` above. No table name exists in two schemas, so nothing would be ambiguous today.

## Migrations

- **One Rust migration per PHP migration,** with the same timestamp and name: `2026_10_11_224000_create_clients_table.rs`. The history lines up, and finding a table's PHP origin stays trivial.
- **The schema builder where it says exactly what the PHP migration said; raw SQL (`tx.query("…").statement()`) where it can't.** From the source, raw SQL is needed for:
  - **Times.**
    - The builder has no `timestamptz` type, and no way to give a column a type of its own.
    - Its `timestamp()` writes `timestamp(6) without time zone`, while PHP's columns are `timestamp with time zone` (`timestampsTz()`, `softDeletesTz()`, …) and, on `users`, `timestamp without time zone`, both without a precision.
    - Those columns get `ALTER TABLE … ALTER COLUMN … TYPE …` in the same migration, or the whole `CREATE TABLE` is written in SQL where that reads better.
    - Reading them is no problem: the `Timestamp` type (jiff's) reads both kinds, and every connection runs in UTC.
  - **The partial, expression index** `inventory_items_sku_unique on inventory.items (lower(sku)) where deleted_at is null`, which the builder can't express.
  - **Creating the five schemas.**

  The `users_email_or_username` check works with the builder's `table.check(…)` and a raw condition.
- **Check every column type against the PHP schema, not by eye:** `make schema-diff` below. Smaller differences, such as `serial` versus identity columns, show up there.
- **Forward-only:** Laravel Rust has no `down()` and no rollback. The PHP version's `down()` methods aren't ported. Going back in production was already a restore from a dump (PHP log 022).
- **Permission syncs:** the PHP migrations named `sync_role_permissions_for_*` run `SyncRolePermissions`. Their Rust versions call the same Rust function. It's idempotent, so running it several times on a fresh install is harmless, and an update still only needs `migrate`.
- **Compiled into the binary** (`laravel::db::migrations!`), so a release can't lose a migration file.
- **The framework's tables** come from the Laravel Rust skeleton's three migrations. They're named like PHP Laravel's (`0001_01_01_000000_create_users_table`, `…_000001_create_cache_table`, `…_000002_create_jobs_table`). The users migration keeps the PHP columns, and its sessions table is Laravel Rust's: `last_activity` is a timestamp there, not PHP's integer.

**A side effect worth knowing:**

- Laravel Rust's `migrations` table has the same columns as PHP Laravel's (`id`, `migration`, `batch`), and it identifies a migration by its file name.
- With the same file names, a PHP database therefore already looks migrated to the Rust app.
- One extra migration that swaps the framework tables could then turn an existing PHP installation into a Rust one in place.

No installation is live, so this isn't planned. It's an option if the order of events changes.

## Checking the schema

`make schema-diff`:

1. runs `pg_dump --schema-only --no-owner --no-privileges` for the five domain schemas plus `public.users`, on a freshly migrated Rust database and on a freshly migrated PHP one;
2. sorts both dumps the same way;
3. diffs them.

- The PHP side comes from a dump checked into the repository (`database/php-schema.sql`, taken once from `dd0b4df`), so neither CI nor the comparison needs the PHP stack running.
- **Phase 1 is done when the diff is empty.** Until parity, CI runs the same check. After parity, the schema is free to move on and the check is removed.

## Seeders

`database/seeders/`, as `#[seeder]` functions:

| PHP | Rust | Runs on a new installation |
|---|---|---|
| `DatabaseSeeder` | `database` (the default) | yes: it calls the five below |
| `RoleSeeder` | `roles`: the roles, permissions and their links, through the same sync function | yes |
| `DefaultUserSeeder` | `default_user`: the first account from `DEFAULT_USER_*`, with a generated password printed once if none is set; an existing account is left alone | yes |
| `LocationSeeder` | `location`: "Главна локација" while there's none | yes |
| `UnitSeeder` | `units`: ком, м, л, мл, кг, г in the installation's language, while there are none | yes |
| `IndustryTemplateSeeder` + `database/templates/power-tool-service.php` | `industry_template` + `database/templates/power-tool-service.json`: tool types, fields and statuses, each part only while its table is empty | yes |
| `DemoSeeder`, `InventoryDemoSeeder` | `demo`, `inventory_demo`: 40 clients with tools, 30 work orders, 20 parts, receipts | no: `make demo` locally |

- **The template becomes a data file** (Cyrillic labels plus English), read at compile time. The Latin labels are still derived from the Cyrillic ones.
- **The installation's language** for the template and the units comes from `APP_LOCALE`, as before.
- **Fake data** in the demo seeders uses the framework's `Faker`. The PHP version's fixed catalog of real tool models comes along as data, so the demo looks the same.

## Importing the PHP data

`make import-php-data` copies a PHP database's data into the Rust one, for the dev data now and for a real installation if one ever moves across:

1. **Dump the data only, from the PHP database** (the PHP stack's `db`, reached through `host.docker.internal:5432`, or any database URL): `pg_dump --data-only` of `public.users` and the five domain schemas. Framework tables are left out, so sessions, cache and queue don't come along.
2. **Restore it into a freshly migrated Rust database,** with triggers off for the restore so foreign keys don't depend on the order, then reset every identity sequence to the table's highest id.
3. **Check:** row counts per table on both sides, and a sign-in with an imported user's existing password. Laravel Rust's `hash::check` accepts PHP's `$2y$` hashes as they are, and it makes `$2y$` hashes itself (spike S3 runs it once).

Because the schemas are identical, there's no transformation step. If the PHP database has migrations the Rust one lacks, or the other way round, the import refuses and says which.

## Tests

- The tests' `DATABASE_URL` points at `service_center_testing`, through `.env.testing` or the environment.
  - Laravel Rust creates numbered copies of it for parallel test processes (`service_center_testing_1`, …), so the database user needs `CREATEDB`. The dev and CI Postgres users have it.
  - Each test runs in a rolled-back transaction ([009](009-tests-and-ci.md)).
- `migrate:fresh --seed` on an empty database, then the seeders again, must change nothing the second time: the PHP version's "seeding again skips it" rule.

## As built (2026-12-08)

Phase 0's spikes S1, S2 and S9 ([011](011-roadmap.md#phase-0-as-built-2026-12-08)):

- **Tables in schemas work** in models, queries and the schema builder, and `references("crm.clients")` gives a qualified foreign key.
- **The search path is set on every connection,** in `src/config/database.rs`: `public, core, crm, work, inventory, billing`.
  - Without it, rebuilding the test databases left a schema behind, and its migration then failed with "relation already exists".
  - The schemas themselves are never dropped, so migrations create them with `CREATE SCHEMA IF NOT EXISTS`.
- **`timestamptz`:** `ALTER COLUMN … TYPE timestamptz` after `create`, as planned; `Timestamp` fields read and write it exactly.
- **Collation:** `COLLATE "sr-Cyrl-x-icu"` through `db::raw!` in `order_by` sorts in Serbian order.
- **The test databases** are `service_center_testing_1`, `_2`, … copied from what `make test-rust` points `DATABASE_URL` at. The Postgres user creates them, and the init script still creates `service_center_testing` itself.

### Update (2026-12-09, Phase 1)

Built as above; the details are in [012](012-phase-1-the-database.md#as-built-2026-12-09).

- **PHP's times are `timestamp(0)`,** not without a precision, as written under [Migrations](#migrations). The connection's time precision is 0, so the builder writes the same, and Laravel Rust cuts times to whole seconds before writing them.
- **`make schema-diff` finds no difference** with the PHP version's schema: names, types, defaults, constraints and indexes.
- **`make import-php-data` copied the PHP dev data,** sequences included, since a data-only `pg_dump` carries their values. Every table's row count matched, every row reads through its model, and an imported password signs in.
- **The demo's work orders and stock** wait for the phases that port the actions they're made through.
