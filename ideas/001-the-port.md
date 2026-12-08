# 001: The port: goal, scope, what carries over and what changes

- **Status:** Accepted ([Q1](questions.md#q1-port-first-change-later), [Q2](questions.md#q2-the-php-repository-after-the-port), [Q7](questions.md#q7-starting-on-a-beta-framework))
- **Date:** 2026-12-07
- **Related:** [002](002-architecture.md), [003](003-database-and-migrations.md), [005](005-api-contract-and-frontend.md), [011](011-roadmap.md), [questions](questions.md)

## Goal

Rebuild Service Center on **Laravel Rust**, Laravel's official Rust framework, as a new project in its own repository with its own Docker environment. The PHP version (Laravel 13 + Angular 22, last commit `dd0b4df` on 2026-10-19) is the reference implementation.

The product itself doesn't change: a web app that replaces the spreadsheets of small service businesses with one place for work orders, clients, their tools and inventory. The first customer is still a power tool service center in Bosnia and Herzegovina, and a car mechanic shop is still the next target (PHP log 001).

## Scope

1. **Parity first.** Everything the PHP version does at `dd0b4df`, done by the Rust backend:
   - sign-in, languages, and the SPA shell;
   - clients, tools (assets) with types and custom fields;
   - work orders with numbering, statuses and the dashboard;
   - settings and users;
   - inventory, parts and labor on work orders, the diagnostic fee;
   - the intake slip PDF;
   - the go-live tooling: release package, install, host check, backups, restore.
2. **Then new work, in Rust only.** The PHP log's deferred list becomes this project's backlog, starting with invoicing ([011](011-roadmap.md#after-parity)).

Not in scope: changing what the app does while porting it. A behavior that looks wrong in the PHP version is noted in [questions](questions.md) and fixed after parity, or before it if it's a real bug, with a test in both versions where that's cheap.

## The three seams that make this a port rather than a rewrite

1. **The same database.** The Rust migrations build the PHP version's final schema, table for table and column for column, in the same five domain schemas (`core`, `crm`, `work`, `inventory`, `billing`). Only the framework's own tables differ: sessions, cache, queue, migrations. So the PHP version's data can be copied in as it is ([003](003-database-and-migrations.md)).
2. **The same API.** The Rust backend answers the same `/api` paths with the same JSON: field names, pagination, validation errors, status codes. The Angular app is copied over with a handful of changes, and its generated API types become the contract the Rust code is checked against ([005](005-api-contract-and-frontend.md)).
3. **The same behavior, checked by the same tests.** The 13 Playwright flows run unchanged against the Rust backend. The 456 Pest tests are the checklist for the Rust tests, area by area ([009](009-tests-and-ci.md)).

Because of 1 and 2, the PHP and Rust backends are interchangeable behind the same frontend while the port is underway. That makes "does the Rust version behave the same?" a question you can check side by side.

## What carries over unchanged

These decisions from the PHP log apply here as written. Where the Rust implementation needs a different mechanism, the record named in the last column says how.

| Decision | PHP log | Rust notes |
|---|---|---|
| Product vision, domains, first customers | 001 | |
| One origin serving the SPA, its assets and the API; the SPA shell with an injected JSON config | 002 | [002](002-architecture.md#how-the-spa-is-served) |
| PostgreSQL with per-domain schemas; `bigint` ids; `numeric(12,2)` money as strings in the API; `numeric(14,3)` quantities; `timestamptz`; stock as a ledger; soft deletes for master data | 003, 018 | [003](003-database-and-migrations.md) |
| One installation per business, with one or more locations | 005, 012 | |
| Languages (Serbian Cyrillic as the source, Latin derived, English behind a flag), BAM, VAT with two linked price fields and the typed amount as the source | 006 | [007](007-languages.md) |
| Assets with custom fields, asset types, statuses mapped to fixed stages, industry templates | 007, 008, 015 | |
| Work orders: intake, numbering, warranty, diagnostic fee, client approval, dashboard | 009, 016, 019 | |
| Inventory: items, units, categories, suppliers, receipts, corrections, reserved and available stock, ordered parts | 010, 018, 019 | |
| Five fixed roles on top of individual permissions; username or email sign-in; 30-day sessions with "remember me" | 011, 014–018 | [006](006-auth-and-permissions.md) |
| Settings for the owner | 017 | |
| The intake slip's content, language and time zone rules | 021 | [008](008-documents-pdf.md) |
| Nightly `pg_dump` backups kept for 14 days, one before every update, a restore command | 022 | [010](010-hosting-and-deployment.md) |
| The Angular structure, PrimeNG + Tailwind, Transloco | 002 | [005](005-api-contract-and-frontend.md) |
| The decision log itself, and the habit of an "As built" section with what was checked | README | [README](README.md) |

## What changes

| Area | PHP version | Rust version | Record |
|---|---|---|---|
| Backend | Laravel 13 on PHP 8.5 (8.3 minimum), nginx + PHP-FPM | Laravel Rust 0.2 (beta) on Rust 1.99+, one compiled binary with its own HTTP server (Axum, Tokio) | [002](002-architecture.md) |
| Packages the framework doesn't replace | Fortify, Sanctum, spatie/laravel-permission, Scramble, laravel-lang, Dompdf, brick/math | our own code, or Rust crates | [002](002-architecture.md#what-laravel-rust-doesnt-provide) |
| Hosting | any PHP host, shared hosting included; cron only | a server that can keep a process running: a small VPS, a container host, or Laravel Cloud | [010](010-hosting-and-deployment.md) |
| Release package | PHP code plus `vendor/` | one Linux binary plus the built Angular app and a few resource folders | [010](010-hosting-and-deployment.md#the-package) |
| Migrations | PHP, with `down()` | Rust, compiled into the binary, forward-only | [003](003-database-and-migrations.md) |
| Local environment | `service-center.localhost`, PHP-FPM container | `service-center-rust.localhost`, a Rust container that rebuilds on save, its own database | [004](004-local-environment.md) |
| Backend tests | Pest | `cargo test` with Laravel Rust's test client | [009](009-tests-and-ci.md) |
| Email | Laravel's mailers (SMTP and others) | Resend or Amazon SES only; Laravel Rust has no SMTP transport | [questions](questions.md) |

## Why this can work, and what could stop it

- **Laravel Rust keeps Laravel's shape:** routes, handlers, middleware, models, migrations, seeders, policies, validation, sessions, queues, scheduling and a CLI. Most PHP classes map to a Rust module with the same job ([002](002-architecture.md#code-organization)).
- **It's a beta.** The first release was on 2026-11-29 and 0.2.0 already broke APIs. Versions are pinned exactly, and upgrades are their own step.
- **Some things the app relies on aren't in the docs.** The framework's source (read on 2026-12-07) settles most of them:
  - tables in other schemas work;
  - PHP's password hashes verify as they are;
  - the session and CSRF cookies fit Angular's defaults;
  - `timestamptz` columns need raw SQL in migrations;
  - there are no soft deletes or translations, so those are ours to write;
  - there are no PDFs, so Typst does them.

  Phase 0 runs each of these as a small test before anything is ported, and each has a fallback ([011](011-roadmap.md#phase-0-scaffold-and-spikes)). If one has no acceptable fallback, the port stops there, which is cheap at that point.
