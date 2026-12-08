# Service Center (Laravel Rust)

A management system for service centers: work orders, clients and the tools or vehicles they bring in, inventory, and soon invoicing, all in one place for a small team. It replaces the spreadsheets that shops like these usually run on.

This is the second implementation. The first is a Laravel 13 (PHP) + Angular app. This one rebuilds it on [Laravel Rust](https://laravel.com/rust/docs/0.x), with the same database schema, the same JSON API and the same Angular frontend, and then continues from there.

## Status

**Phase 0 is done** (2026-12-08): the stack runs, the framework questions are answered, and the Angular app loads from the Rust backend. **Phase 1, the database, is next.** The plans are in [`ideas/`](ideas/README.md):

- [001](ideas/001-the-port.md): what the port is, and what carries over and what changes;
- [011](ideas/011-roadmap.md): the phases, from scaffolding to parity with the PHP version, and the backlog after it;
- [questions](ideas/questions.md): open questions, and the answers so far.

## Stack

| Part | Choice |
|---|---|
| Backend | Laravel Rust 0.2.0 (beta) on Rust 1.100: Axum, Tokio, SQLx |
| Database | PostgreSQL 18, one schema per domain (`core`, `crm`, `work`, `inventory`, `billing`) |
| Frontend | Angular 22, PrimeNG 22 + Tailwind 4, Transloco (carried over from the PHP version) |
| PDFs | Typst, rendered inside the binary |
| Local environment | Docker: nginx, the Rust dev container, the Angular dev server, Postgres |
| Production | one Linux binary behind a reverse proxy, one installation per business |

## Local development

Needs Docker and [mkcert](https://github.com/FiloSottile/mkcert) with its root installed (`mkcert -install`).

```sh
make up                   # https://service-center-rust.localhost; creates .env, its APP_KEY and the certificate
make app c="migrate"      # the app's console commands: migrate, migrate:fresh --seed, route:list, …
make demo                 # sample clients and tools
make schema-diff          # the migrations' schema against the PHP version's
make import-php-data      # replaces this app's data with the PHP database's (PHP_DATABASE_URL in .env)
make test                 # cargo test + Vitest
make e2e                  # Playwright
make lint                 # clippy
```

- The first start compiles the backend, which takes about a minute. After that, saving a `.rs` file rebuilds and restarts it in a few seconds.
- Put the PrimeUI license key in `.env` as `PRIMEUI_LICENSE`, or PrimeNG shows a license badge. Never commit it.
- To run next to the PHP project's stack, set `HTTP_PORT=8080` and `HTTPS_PORT=8443` in `.env`. The database's host port is 5433.

The full list of commands is in [ideas/004](ideas/004-local-environment.md#developer-commands-makefile).
