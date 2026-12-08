# 012: Phase 1, the database: the plan

- **Status:** Accepted on 2026-12-09, with the recommended choices; built the same day ([As built](#as-built-2026-12-09))
- **Date:** 2026-12-08
- **Related:** [003](003-database-and-migrations.md) (the decisions this phase builds), [011](011-roadmap.md#phase-1-the-database), PHP log 003, 012, 014–019

[003](003-database-and-migrations.md) decides what the database is: the PHP version's schema, unchanged. This record is the work list for building it, and the few choices 003 leaves open.

## What gets built

**20 migrations,** each with its PHP name, from the 21 at `dd0b4df`:

| PHP migration | Rust |
|---|---|
| `0001_01_01_000000_create_users_table` | `users` with the PHP columns and the `users_email_or_username` check; Laravel Rust's `sessions`. No `password_reset_tokens` |
| `…_000001_create_cache_table`, `…_000002_create_jobs_table` | the framework's macros, as now |
| `…_000003_create_domain_schemas` | the five `CREATE SCHEMA IF NOT EXISTS` |
| `2026_10_11_161340_create_personal_access_tokens_table` | **not ported**: it only existed for Sanctum |
| `2026_10_11_161419_create_permission_tables` | spatie's five tables in `core`, as spatie's migration made them |
| the eight table migrations (clients through work-order lines) and `2026_10_14_100000_add_language_to_users` | the same tables, columns, defaults, indexes and foreign keys, in the same order |
| the five `sync_role_permissions_for_*` | each calls `actions::core::sync_role_permissions` |

- **The `work_orders.numbering` row** that the locations migration inserts comes along, with the year it runs in.
- **Only the final state counts.** Migration 2026_10_13_110000 adds `inventory.stock_movements.order_id` and the diagnostic-fee columns, as the PHP one does, and the next schema check compares the result.

**Supporting code:**

- **Enums:** the 11 enums in `src/enums/<domain>/`, with their PHP values. `Role::permissions()` and `WorkStage::closed()`/`used()` come with them; `Language` waits for Phase 2.
- **`actions::core::sync_role_permissions`:**
  - creates the 16 permissions and 5 roles in enum order, with `guard_name = 'web'`, as spatie's `findOrCreate` does;
  - sets each role's permissions to exactly its list;
  - is idempotent, as in PHP.
- **Models:** the 22 PHP models in `src/models/<domain>/`, with their tables, column types and relationships, and the `archived_at` and `deleted_at` columns. They have no handlers yet. The factories for `User`, `Client` and `Asset` come with them, because the demo seeders and the later tests use them.
- **`support::serbian_latin`,** moved forward from Phase 2: the template, units and location seeders need it for `sr-Latn` installations.
- **Seeders, as in [003](003-database-and-migrations.md#seeders):**
  - `database`, which runs `roles`, `default_user`, `location`, `units` and `industry_template`;
  - `demo` and `inventory_demo`.

  The template becomes `database/templates/power-tool-service.json`. `DEFAULT_USER_*` move into `.env.example`.
- **Tests start from the installation's seed,** as the PHP tests did (`$seed = true`): `src/testing.rs` seeds the `database` seeder into the test databases.
- **`make schema-diff` and `make import-php-data`,** as in [003](003-database-and-migrations.md#checking-the-schema).

## How PHP's schema calls are written

| PHP | Rust |
|---|---|
| `id()`, `string('x', 20)`, `text`, `boolean`, `decimal(12, 2)`, `jsonb` | the builder's equivalents (`id()`, `string("x").length(20)`, …) |
| `foreignId('x_id')->constrained('crm.clients')` | `foreign_id("x_id").references("crm.clients")`. `nullOnDelete()` and `cascadeOnDelete()` carry over |
| `timestampsTz()`, `softDeletesTz()`, `timestampTz('x')` | the builder's columns, then `ALTER COLUMN … TYPE timestamptz` in the same migration |
| `timestamp('x')` on `users` | `ALTER COLUMN … TYPE timestamp`. PHP writes it without a precision; Laravel Rust writes `timestamp(6)`. They're the same in Postgres but dump differently |
| `unsignedInteger('position')` | whatever gives PHP's `integer`: the schema check settles it |
| the partial index on `lower(sku)`, the schemas, the numbering row | raw SQL through `tx.query(…)` |
| spatie's named composite primary keys | the same names, raw SQL if the builder can't name them |

Wherever the builder's output differs from PHP's in a way the check catches (a name, a type, an order), raw SQL wins. The goal is an empty diff, not builder purity.

## Choices to agree

1. **Where `database/php-schema.sql` comes from.**
   - I run the PHP repository's own migrations at `dd0b4df` against a new, empty database in this project's Postgres, `php_reference` on port 5433, with host PHP. Then `pg_dump --schema-only` writes the file.
   - Process variables override the PHP `.env`, so the PHP project's database isn't touched. I check the target with `php artisan db:show` before migrating.
   - The only trace in the PHP repository is a line in its ignored `storage/logs/`.
2. **Checking the seed the same way.**
   - `php artisan db:seed` on that same database, with fixed `DEFAULT_USER_*`, gives the reference rows.
   - The Rust seed is compared with them once, leaving out timestamps and the password hash, and the result goes in the As built.
   - A Rust test then keeps the seed's counts and names from drifting.
   - `php_reference` stays afterwards as the reference, and `make schema-diff` can rebuild the dump from it.
3. **The import needs the PHP database.** `make import-php-data` reads it at `host.docker.internal:5432`.
   - To check it, I start only the PHP project's `db` container (`docker compose up -d db` there), dump its data read-only, and stop it again.
   - Its web container would clash with this stack's ports, so it stays off.
   - Alternatively, you start it yourself when you want the import.
4. **IDs are `u64` in Rust,** as in the skeleton's `User`, while Postgres keeps `bigint`. Nothing in the app is negative.
5. **`users.email` becomes nullable,** as in PHP, which the skeleton's `User` and the framework's default user provider assume it isn't.
   - If `#[derive(Authenticatable)]` won't take an optional email, Phase 1 adds a small user provider of our own: email or username, lowercase.
   - [006](006-auth-and-permissions.md#signing-in) needs that provider for sign-in anyway.
   - The sign-in endpoints themselves stay in Phase 2.

## Done when

The conditions in [011](011-roadmap.md#phase-1-the-database), checked like this:

- **`make schema-diff` is empty,** apart from the expected framework tables: `sessions`, the cache and queue tables, `migrations`, no `password_reset_tokens` or `personal_access_tokens`.
- **A fresh install's seed matches the PHP one row for row** (choice 2), and running the seeders a second time changes nothing.
- **The PHP dev data imports,** the row counts match table by table, and every model reads its imported rows: a test-only command or test reads each table through its model.
- **An imported user's password verifies** with `hash::check` (spike S3 again, on real data).
- **Ported tests:**
  - the seeding parts of the PHP `InstallTest` (a new database gets the roles, the owner, a location, units and the template; running it again keeps the first account);
  - the role-permission table from `PermissionsTest`, at the data level: each role holds exactly its permissions.

  Their HTTP parts wait for the phases that build those endpoints.
- `make lint` and `make test` pass.

## As built (2026-12-09)

Everything above, apart from the demo's work orders and stock (below). The five choices went as recommended.

**Checked:**

- **The schema is the PHP version's, byte for byte.**
  - `database/php-schema.sql` comes from the PHP repository's own migrations at `dd0b4df`, run with host PHP against `php_reference` (choice 1).
  - `make schema-diff` compares the 587 lines of both `pg_dump`s and finds no difference.
- **The seed is the PHP version's, row for row** (choice 2).
  - PHP's `db:seed` on `php_reference` and the Rust seed on a fresh database write the same rows to the 11 tables, sequences included, leaving out times and the password hash.
  - The only difference is the sequence of `personal_access_tokens`, which isn't ported.
  - `tests/install.rs` keeps the counts and names, and checks that seeding again changes nothing.
- **The PHP dev data imports** (choice 3).
  - `make import-php-data` copied 20 users, 100 clients, 121 tools, 60 work orders, 155 stock movements and the rest.
  - Every one of the 25 tables has the PHP row count, and the 20 sequences have the PHP values.
  - `import:check` reads every row through its model, and the imported `admin` signs in with their PHP password.
  - The PHP project's `db` container was started for it and stopped again. This app's dev database now holds that data.
- **Ported tests:**
  - the seeding parts of `InstallTest` and the role table of `PermissionsTest` (`tests/install.rs`);
  - `SearchTextTest`;
  - the Latin form of every label the seed writes, against `SerbianLatin`'s output.

  29 Rust tests and the 40 Vitest specs pass. Clippy and rustfmt are clean.

**Different from the plan:**

- **Times are `timestamp(0)`, not without a precision.** PHP's schema grammar writes `timestamp(0)`, which [003](003-database-and-migrations.md) and the table above had wrong.
  - The connection's time precision is 0 (`src/config/database.rs`). The builder then writes `timestamp(0)`, and Laravel Rust cuts times to whole seconds before writing them, as Carbon's format did.
  - `support::schema::timestamptz` makes the `Tz` columns `timestamp(0) with time zone`.
- **The schema builder gave PHP's names everywhere:**
  - unique keys as constraints;
  - index and foreign key names from the dotted table name;
  - composite primary keys with `.name("…_pkey")`.

  Raw SQL was only needed for the schemas, the partial `lower(sku)` index and `timestamptz`.
- **The demo seeds clients and tools only.** PHP's demo makes its 30 work orders through `CreateWorkOrder` and `ChangeWorkOrderStatus`, and its stock through `ReceiveStock` (`InventoryDemoSeeder`). Those parts come with Phases 5 and 7, which port the actions ([011](011-roadmap.md)).
- **`Language`** came with the other enums, with `Language::installation()` (APP_LOCALE) for the seed. The rest of it is Phase 2's.
- **`users.email` is an `Option<String>` that `#[derive(Authenticatable)]` accepts** (choice 5), because the derive only reads the field's name. No user provider of our own was needed yet. Signing in by username or email is Phase 2's.
- **Model hooks came forward for the models the demo creates:**
  - `Client` and `Asset` keep `search_text` up to date in `creating` and `updating` hooks, as PHP's `saving` hooks did; a person loses any tax numbers. So `support::search_text` came forward too.
  - `User` stores the email and username lowercase.
  - `Item` and `WorkOrder` get theirs in their phases.
- **`search_text` transliterates with `deunicode`,** where PHP used `Str::ascii`.
  - Letters, digits, spaces and common symbols come out as PHP's did, tested against PHP's output.
  - Rare characters can differ: Roman numerals, fractions, `ℓ`, `µ`, full-width letters, a zero-width space. None of them occurs in names, phone numbers or tool models.
- **PHP stored a tool without custom field values as `[]`,** the JSON of an empty PHP array (21 of the dev data's 121). `CustomFields` reads both `[]` and objects, and writes `{}`.
- **A Laravel Rust factory can't wait for the database.**
  - PHP's `AssetFactory` looked up the template's types and power sources while creating. `AssetFactory::from_template()` loads them first, then picks catalog tools that fit them.
  - Laravel Rust's `Faker` has no Serbian names, so `support::fake` has short lists, with the five streets of PHP Faker's `sr_Latn_RS`.
- **`StockLevel`'s model key is `item_id`,** because a model has one key and the table has two. It stays read-only, as in PHP.
- **The role sync finds before it creates,** as spatie's `findOrCreate` did. An upsert would move the sequences on with every run.
- **`User`'s morph name is the PHP class** (`#[model(morph = "App\\Models\\User")]`), so `core.model_has_roles` rows are the PHP version's.
- **Seeders print with `println!`,** because a seeder can't reach the command's `Console`.
- **Tests:**
  - `seed_once(database)` gives every test the installation's seed, with the PHP tests' settings (`DEFAULT_USER_*`, `APP_LOCALE=sr-Cyrl`, three languages).
  - Seeded test databases are shared by every test, whatever its settings. Tests that seed in another language therefore use `app::testing::without_seed()`.
- **New dependencies:** `deunicode`, and `rand` (already in the tree) for the demo's one to three tools per client.
- **`import:check` is a console command,** so a real installation's import can be checked the same way. The import's `--disable-triggers` needs a superuser, which the dev database's user is.
