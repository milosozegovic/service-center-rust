---
name: database-and-models
description: Builds models, relationships, typed queries, migrations, schema changes, and factories in Laravel for Rust. Use when creating or modifying models under src/models/, writing migrations under database/migrations/, querying the database, or defining factories.
---

# Database, Models & Migrations

Consult the installed framework docs (locate via `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`) for full API details: `models.md`, `model-relationships.md`, `migrations.md`, `schema.md`, `queries.md`, `pagination.md`, `factories.md`, and `database.md`.

## Models & Relationships

- Annotate model structs with `#[model]`. The macro automatically derives `Clone`, `Debug`, and `Serialize`—do not derive them again yourself.
- Mark columns that have database defaults with `#[default]` so `create!` lets you omit them and returns the database-assigned values. Wrap nullable columns in `Option<T>`.
- Keep each model and its factory together in `src/models/<domain>/<model>.rs`, re-exported from the domain's `mod.rs`. Enums live in `src/enums/<domain>/` and policies in `src/policies/<domain>/` (`ideas/002-architecture.md`).
- Tables live in per-domain Postgres schemas: `#[model(table = "crm.clients")]`. The schema must match the PHP version's exactly (`ideas/003-database-and-migrations.md`).
- Filter and order with typed model columns (`Post::votes.gt(100) & Post::published_at.is_not_null()`, `Post::published_at.desc()`) so column names and types are checked at compile time.
- Write records with `create!` and `update!`, using `#[laravel::input(fills = Post)]` fill structs for request data so untrusted fields can never be mass-assigned.
- Relationships (`#[belongs_to]`, `#[has_many]`, `#[has_one]`, `#[belongs_to_many]`) are never lazy-loaded in Laravel for Rust. Eager load what you need with `.with(...)` (e.g., `.with((Post::user, Post::comments))`), or query them explicitly via `post.comments()`.
- Use `with_count` instead of loading full relationships just to count them, chunk large datasets rather than loading everything into memory, and pair pagination with a deterministic `order_by` (adding a unique tie-breaker like `Post::id.desc()` when order matters).
- Never interpolate untrusted input into raw SQL; bind parameters and allow-list any user-chosen sort columns.

```rust
// src/models/post.rs
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Comment, User};

#[model]
pub struct Post {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    #[default]
    pub votes: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub comments: HasMany<Comment>,
}
```

## Migrations & Schema

- Generate migrations with `make app c="make:migration create_posts_table"`. Migrations are Rust files in `database/migrations/` that compile into the binary via `build.rs`. While porting, each one has the same name as the PHP migration it ports.
- Migrations are forward-only—there is no `down` function or rollback command. Never edit or rename a migration that has already run in a shared or production environment; write a new forward migration instead. During local development before deploy, you can edit an unshipped migration and rebuild with `make fresh`.
- Accept `&mut AnyTransaction<'_>` by default so Laravel runs the migration inside a transaction. Accept `&AnyConnection` only when a statement cannot run in a transaction (such as a concurrent PostgreSQL index build or a batched backfill).
- This project's Postgres specifics, all checked in Phase 0:
  - Create a domain schema with raw SQL, `CREATE SCHEMA IF NOT EXISTS core`; the schema builder has no helper, and schemas are never dropped by `migrate:fresh`.
  - Every domain schema must be on the search path in `src/config/database.rs`, or `migrate:fresh` and the test databases' rebuild leave its tables behind.
  - Name the table for foreign keys to other schemas: `.references("crm.clients")`. `constrained()` guesses an unqualified table.
  - `timestamp()` creates `timestamp without time zone`; for the PHP version's `timestamptz` columns, `ALTER COLUMN … TYPE timestamptz` in the same migration.
  - Partial and expression indexes are raw SQL through `tx.query(...)`.
- Use the built-in macros for framework-managed tables rather than hand-writing their schemas: `laravel::cache::tables!()`, `laravel::feature::table!()`, `laravel::queue::tables!()`, `laravel::session::table!()`, and `laravel::workflow::tables!()`.

```rust
// database/migrations/2026_10_27_143000_create_posts_table.rs
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["user_id", "published_at"]);
        })
        .await
}
```
