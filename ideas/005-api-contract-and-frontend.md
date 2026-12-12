# 005: The API contract and reusing the Angular frontend

- **Status:** Proposed. The frontend was copied in Phase 0 ([As built](#as-built-2026-12-08)).
- **Date:** 2026-12-07
- **Related:** [001](001-the-port.md), [002](002-architecture.md), [006](006-auth-and-permissions.md), [009](009-tests-and-ci.md), PHP log 002, 014

The Angular app is reused, with as few changes as possible. Laravel Rust's own frontend story is Inertia with React, Vue or Svelte; Angular isn't one of its adapters, and rewriting 7,600 lines of working TypeScript and 63 templates would be a second project. Angular stays a separate SPA talking to a JSON API, which is exactly how the PHP version works.

So the line between the two halves stays where it is: **the `/api` contract.** If the Rust backend answers the same requests with the same JSON, the frontend can't tell the difference.

## Copying the frontend

- **In Phase 0, from the PHP repository at `dd0b4df`:** `git archive dd0b4df frontend | tar -x -C ../service-center-rust`. That copies the committed files only, so no `node_modules`, `dist/`, test reports or local files come along.
- **The new repository's first commit with it says where it came from** (repository and commit), since the history doesn't come along.
- **Unchanged:**
  - the structure (`core/`, `layout/`, `pages/`, `shared/`) and its rules (PHP log 002);
  - PrimeNG 22 with the PrimeUI key from `.env`, Tailwind 4, Transloco, the translations;
  - the Vitest specs and the Playwright specs;
  - Node 24 in a container.
- **The PrimeUI key never goes into the repository,** which is public now. It stays in `.env` (git-ignored) and reaches the browser through the page config, as before. PrimeTek's terms forbid publishing it, and the PHP repository's early history still holds an old copy of it, which isn't copied.

## What changes in the Angular app

The full list, expected to stay short:

| Change | Where | Why |
|---|---|---|
| The CSRF refresh goes to `/api/csrf-cookie` instead of `/sanctum/csrf-cookie` | `core/auth/auth-interceptor.ts` and its spec | there's no Sanctum; one route in the Rust app sets a fresh `XSRF-TOKEN` |
| `make api-types` reads the Rust app's OpenAPI document | `Makefile`, not the Angular code | Scramble is gone ([below](#generated-types)) |
| The Playwright base URL becomes `https://service-center-rust.localhost` | `playwright.config.ts` | the new local domain ([004](004-local-environment.md)) |
| Comments that name Laravel classes (Fortify, Sanctum, `SetLanguage`) point to the Rust modules | a few comments | so the comments stay true |

Anything else the port seems to need in the frontend is first treated as a contract difference to fix in Rust. Changing the frontend is the last resort, and it's recorded here when it happens.

## The contract to keep

Taken from the PHP log (002, 014) and the generated `api-schema.ts`:

- **Paths and methods** as listed in the PHP records (014–021), under `/api`, all behind the session.
- **Field names** in snake_case, as before.
- **Single records** wrapped in `data`: `{"data": {...}}`.
- **Lists** in Laravel's resource-pagination shape:
  - `data`;
  - `links` (`first`, `last`, `prev`, `next`);
  - `meta` (`current_page`, `from`, `last_page`, `links`, `path`, `per_page`, `to`, `total`).

  Laravel Rust's own `Paginator` serializes differently: the same values at the top level, with no `meta`. So the Rust app has its own small `Paginated<T>` response type, built from the framework's paginator.
- **List parameters:**
  - `search`;
  - `sort` (`name`, or `-name` for descending), with an unknown sort refused with a 422;
  - `page`;
  - `per_page` (default 25, at most 100). Laravel Rust reads `page` itself; `per_page` is read by our list helper.
- **Booleans in query strings** arrive as `1`/`0` (`queryParams()` in `core/api/api.ts`); `true`/`false` are accepted too.
- **Money and quantities** go out as strings (`"12.50"`, `"2.500"`) and come in as JSON numbers, parsed without passing through a float ([002](002-architecture.md#money)).
- **Timestamps** go out as ISO 8601 strings in UTC. The fraction of a second may be written differently from PHP's `.000000Z`, which the frontend doesn't care about, since it only parses them. Dates without a time (`expected_on`, date custom fields) go out as `YYYY-MM-DD`.
- **Enums** go out as their values (`front_desk`, `waiting_for_parts`, …).
- **Status codes:**

  | Code | When |
  |---|---|
  | 200 | success |
  | 201 | created, with the record |
  | 204 | archiving, or sign-out |
  | 401 | not signed in, or deactivated |
  | 403 | not allowed |
  | 404 | unknown record or `/api` path |
  | 419 | CSRF token expired, which the SPA retries once |
  | 422 | validation |
  | 429 | too many sign-in attempts |
  | 503 | maintenance |

  Every one is JSON under `/api`, never an HTML page or a redirect.
- **Validation errors** in Laravel's shape, `{"message": "…", "errors": {"field": ["…"]}}`, in the user's language ([007](007-languages.md)). Laravel Rust already uses this shape.

## Generated types

The Angular code uses the generated types two ways:

- by **operation id**: `ApiResponse<'clients.index'>`, `ApiQuery<'items.index'>`, `ApiBody<…>`, about 50 operations;
- by **schema name**: `ClientResource`, `WorkOrderResource`, and the enums `Permission`, `Role`, `WorkStage`, `StatusColor`, `LineKind`, `Language`, …

If the Rust app's OpenAPI document keeps those names, `api.ts` and every component stay as they are.

- **`utoipa`** describes the API in the Rust code:
  - `#[derive(ToSchema)]` on the response structs, named exactly like the PHP resources (`ClientResource`), and on the enums;
  - `#[utoipa::path(…, operation_id = "clients.index", …)]` on each handler;
  - an `#[derive(OpenApi)]` list.

  Unlike Scramble it doesn't infer anything, so each handler carries its own annotation. Spike S7 checks that it fits Laravel Rust's handlers.
- **`make api-types`:**
  1. runs the app's `api:export` command, which writes `frontend/openapi.json`;
  2. runs the same `openapi-typescript` command as before;
  3. runs Prettier;
  4. deletes the JSON.
- **The PHP version's `api-schema.ts` is the target.** It comes with the frontend copy, so after `make api-types`, `git diff` on that file shows exactly where the Rust API differs from the PHP one. Each phase brings its operations to no diff, or records the difference here with the reason.
- **Keeping the annotations honest:** the permission test calls every endpoint ([009](009-tests-and-ci.md)). It can also check each successful response against the schema in the OpenAPI document, so an annotation that drifts from the real JSON fails a test.
- **The `ValidationError` type** in `api.ts` reads Scramble's `ResponseValidationException`. The Rust document gives its 422 response the same name, or `api.ts` changes that one line.

## The SPA shell and the page config

The shell's injected config stays the same JSON, so `main.ts` and `APP_CONFIG` don't change:

- `app`: `name`, `env`, `version`;
- `business`: `name`, `vat_payer`, `vat_rate`;
- `locale` and `languages`;
- `user`: the same `UserResource`, or `null`;
- `primeuiLicense`.

How the Rust app serves it is in [002](002-architecture.md#how-the-spa-is-served).

## As built (2026-12-08)

Copied with `git archive dd0b4df frontend` from the PHP repository: 191 files, without `node_modules` or build output. No PrimeUI key or other secret was in them.

**Changed:**

- **The CSRF refresh** goes to `/api/csrf-cookie`, in `auth-interceptor.ts` and its spec. The Rust route answers 204 and sets a fresh `XSRF-TOKEN`.
- **Playwright's base URL** is `https://service-center-rust.localhost`. `make e2e` and the e2e container already pass it.
- **Not in the list above:** the Angular dev server's `allowedHosts` in `angular.json`. Without `service-center-rust.localhost` there, the dev server refuses requests that nginx passes on.
- **Comments citing the PHP decision log** as `ideas/NNN` now say `PHP log NNN`: 57 references in 44 files. In this repository `ideas/017` would point at the wrong record, or at none. The generated `api-schema.ts` wasn't touched, because Phase 3 regenerates it.

**Not changed yet:** comments naming PHP classes (Fortify, `ClientRequest`, `MoneyTest.php`). Each is updated when the phase that ports its class gives it a Rust module to point to.

**Checked:** the 40 Vitest tests pass, and the app boots against the Rust backend to its sign-in page ([011](011-roadmap.md#phase-0-as-built-2026-12-08), S11).

**Phase 2:**

- `change-password.ts` names `src/http/handlers/core/user_passwords.rs` instead of Fortify.
- The e2e helper's comment says the XSRF header is for `PreventRequestForgery`, not Sanctum.

No code in the Angular app changed. The SPA reads the new answers as it read PHP's.

**Phase 3** ([014](014-phase-3-clients-and-api-conventions.md#as-built-2026-12-12)):

- `api-schema.ts` stays the PHP version's until every operation is in Rust.
- `make api-diff` compares the Rust description with it, block by block and without doc comments. Phase 3 ends with its 28 blocks matching.
- Where Scramble was wrong and the types depend on it (`clients.store`'s 200, for example), the Rust description says the same; it's corrected together with `api.ts` after parity.
- Responses are checked against the description in the tests, as suggested above.
- `frontend/scripts/api-diff.mjs` is new. Nothing in the Angular app changed.
