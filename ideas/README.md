# ideas/

The decision log for Service Center on Laravel Rust. Each file records *why* something was decided, so it can be revisited later without working out the reasoning again.

This project rebuilds the PHP version of Service Center (Laravel 13 + Angular, in the sibling `service-center` repository) on [Laravel Rust](https://laravel.com/rust/docs/0.x). The product decisions made there still stand. This log records how they carry over and everything that changes with the new stack. Where a record says "PHP log 014", it means `service-center/ideas/014-clients.md` in that repository.

## Conventions

- `NNN-topic.md` is a decision record or design note. Numbers only grow; never renumber.
- Every record starts with a status:
  - **Proposed**: written up, not yet agreed.
  - **Accepted**: agreed; the code should follow it.
  - **Superseded by NNN**: replaced; kept for history.
- When a decision changes, add a new record (or a dated "Update" section) instead of silently rewriting the old one.
- When a step is built, its record gets an **As built** section: what differs from the plan, and what was checked.
- [`questions.md`](questions.md) holds open questions and suggestions. Answered items move into the relevant record and are marked resolved.

## Index

| # | Topic | Status |
|---|---|---|
| [001](001-the-port.md) | The port: goal, scope, what carries over and what changes | Accepted |
| [002](002-architecture.md) | Architecture on Laravel Rust: one binary, the Angular SPA, code layout | Proposed (exact version pins accepted, updated after Phase 0) |
| [003](003-database-and-migrations.md) | The same database: schemas, migrations, seeders, importing the PHP data | Accepted (built in Phase 1) |
| [004](004-local-environment.md) | Local Docker environment at https://service-center-rust.localhost | Proposed (domain accepted, set up) |
| [005](005-api-contract-and-frontend.md) | The API contract and reusing the Angular frontend | Proposed (frontend copied) |
| [006](006-auth-and-permissions.md) | Sign-in, sessions, roles and permissions | Proposed (sign-in built) |
| [007](007-languages.md) | Languages on the server: translations, validation messages, documents | Proposed (option a confirmed, `lang` module built) |
| [008](008-documents-pdf.md) | PDFs without Dompdf | Accepted (built in Phase 9) |
| [009](009-tests-and-ci.md) | Tests and CI | Proposed |
| [010](010-hosting-and-deployment.md) | Hosting and deployment of a Rust binary | Accepted (built in Phase 10) |
| [011](011-roadmap.md) | Roadmap: starting, reaching parity, continuing | Accepted (Phases 0 to 10 done) |
| [012](012-phase-1-the-database.md) | Phase 1, the database: the plan | Accepted (built) |
| [013](013-phase-2-sign-in-and-languages.md) | Phase 2, the shell, sign-in and languages: the plan | Accepted (built) |
| [014](014-phase-3-clients-and-api-conventions.md) | Phase 3, clients, permissions and the API conventions: the plan | Accepted (built) |
| [015](015-phase-4-tools-and-custom-fields.md) | Phase 4, tools, tool types and custom fields: the plan | Accepted (built) |
| [016](016-phase-5-work-orders.md) | Phase 5, work orders, part 1: the plan | Accepted (built) |
| [017](017-phase-6-settings-and-users.md) | Phase 6, settings and users: the plan | Accepted (built) |
| [018](018-phase-7-inventory.md) | Phase 7, inventory, part 1: the plan | Accepted (built) |
| [019](019-phase-8-parts-and-labor.md) | Phase 8, parts and labor on work orders: the plan | Accepted (built) |
| [020](020-phase-9-intake-slip.md) | Phase 9, the intake slip: the plan | Accepted (built) |
| [021](021-phase-10-going-live.md) | Phase 10, going live: the plan | Accepted (built) |
| [questions](questions.md) | Open questions and suggestions | Open |
