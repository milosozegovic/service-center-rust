# Open questions and suggestions

The working list for our discussions. Each item gives the question, why it matters, the options, and my recommendation (★). Once a question is answered, the outcome goes into the relevant record and the item moves to [Resolved](#resolved).

## Deferred and to confirm

**From the PHP project, still open.** These are in the PHP repository's `ideas/questions.md` and carry over unchanged:

- **With the pilot shop:**
  - the default statuses;
  - labor pricing;
  - who logs in;
  - their Excel sheets;
  - ijekavian;
  - who can be assigned work orders;
  - the template's tool types and fields, and the "Алати" wording;
  - whether a manager may edit settings;
  - who receives goods and who sees purchase prices;
  - the intake slip's terms.
- **With the accountant:**
  - where PDF invoices end and fiscal receipts begin;
  - invoice numbering and corrections;
  - the JIB and PDV number lengths;
  - VAT rounding per line or per invoice;
  - the wording for businesses outside the VAT system.
- **Before go-live:**
  - the domain;
  - off-server backups;
  - PrimeTek's answer about expired Community keys;
  - renewing the PrimeUI key before 2027-10-11.

**New with the port:**

- **Email provider** (after parity): Laravel Rust only sends through Resend or Amazon SES, and has no SMTP transport. **Resend ★** for its simplicity, SES if the servers end up on AWS. Writing an SMTP transport with `lettre` is possible if a business must use its own mail server.
- **Fortify's unused routes** ([020](020-phase-9-intake-slip.md#as-built-2026-12-13)): the PHP version's types still have five operations no screen calls: `password.email` (forgot password), `password.update` (reset it), `user-profile-information.update`, `password.confirmation` and `password.confirm.store`. Fortify registered them, and the first two need email. **Left out until the email provider ★,** when the password reset screens come, and recorded in [005](005-api-contract-and-frontend.md) as a difference until then. The other way is to port them now, with a reset that can't send its link.
- **The roles tables** ([006](006-auth-and-permissions.md#roles-and-permissions)): kept in spatie/laravel-permission's shape for parity. Simplifying them (for example a `role` column on `users`) is a candidate for after parity.

## Suggestions (no decision needed now)

- **Run both backends side by side while porting:** the same Angular app and Playwright suite against `service-center.localhost` and `service-center-rust.localhost` ([004](004-local-environment.md)).
- **Validate responses against the OpenAPI document in tests,** so the annotations can't drift from the real JSON ([005](005-api-contract-and-frontend.md#generated-types)). Adopted in Phase 3 ([014](014-phase-3-clients-and-api-conventions.md), choice 4).
- **Upgrade the framework early and often** while it's in beta. Small upgrades are easier than one large one at 1.0.

## Resolved

### Q0. Reuse the Angular frontend?

**Answer (2026-12-07, your request):** yes, with the changes needed to work with the new backend. Inertia with React, Vue or Svelte (Laravel Rust's default) was not considered. Recorded in [005](005-api-contract-and-frontend.md).

### Q1. Port first, change later?

Options were: a) parity first, b) improve while porting.

**Answer (2026-12-08):** a). The Rust version first does everything the PHP version does at `dd0b4df`, with the same schema, API and behavior. Improvements wait until parity. Recorded in [001](001-the-port.md#scope).

### Q2. The PHP repository after the port

Options were: a) frozen at `dd0b4df` as the reference, b) both maintained until the Rust version has been live for a while.

**Answer (2026-12-08):** a). No new features there. A real bug found while porting is fixed in Rust, and in PHP only if it's still in use meanwhile. Archived after parity. Recorded in [011](011-roadmap.md#parity).

### Q3. "Reuse the existing database": what exactly?

Options were: a) the same schema in a new database, with the data copied in on demand; b) the Rust app connecting to the PHP project's database.

**Answer (2026-12-08):** a). The Rust project has its own Postgres container, its migrations build the PHP version's schema exactly, and `make import-php-data` copies the PHP dev database's data in whenever it's wanted. Recorded in [003](003-database-and-migrations.md#importing-the-php-data).

### Q4. Production hosting

Options were: a) a small Linux VPS, b) a container host, c) Laravel Cloud.

**Answer (2026-12-08):** a): the binary under systemd, Caddy for HTTPS, PostgreSQL on the same machine. The details are settled in Phase 10. Recorded in [010](010-hosting-and-deployment.md#where-it-can-run).

### Q5. License for a public repository

Options were: a) make it private, b) public with no license file, c) public with an open-source license.

**Answer (2026-12-08):** a), private like the PHP repository, so there's no license file. Nothing secret goes into it either way: the PrimeUI key, `.env` files, client data and database dumps stay out. Recorded in [011](011-roadmap.md#phase-0-scaffold-and-spikes).

**Update (2026-12-08):** the repository stays public, with no license file, which is option b): anyone can read it, but nobody may reuse it. Everything above about keeping secrets, client data and other projects' details out still applies.

### Q6. The local domain

Options were: a) `https://service-center-rust.localhost`, b) the PHP version's `https://service-center.localhost`.

**Answer (2026-12-08):** a), so both stacks can run at once with their own certificates and cookies. Recorded in [004](004-local-environment.md).

### Q7. Starting on a beta framework

Options were: a) start now and pin exact versions, b) Phase 0 and Phase 1 now, then pause until 1.0.

**Answer (2026-12-08):** a). Each framework upgrade is its own small step, with the tests as the safety net. Recorded in [002](002-architecture.md#stack) and [011](011-roadmap.md#phase-0-scaffold-and-spikes).

### Q8. The skeleton's agent instructions

Options were: a) keep them, adapted to this project; b) leave them out.

**Answer (2026-12-08):** a).

- `AGENTS.md` is rewritten for this project: the port, `ideas/`, the Docker commands, the conventions and the public repository.
- `CLAUDE.md` is the one line that includes it.
- Seven skills are kept in `.agents/skills/`, adapted: the JSON API instead of Inertia, this project's layout and Docker commands, and the Postgres specifics from Phase 0. `inertia-frontend` is dropped.
- The framework's docs live in the app container's Cargo registry, so the docs-path script copies them to `.laravel-rust-docs/<version>/` (git-ignored) when it runs on the host.

Recorded in [011](011-roadmap.md#phase-0-as-built-2026-12-08).
