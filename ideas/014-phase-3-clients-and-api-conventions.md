# 014: Phase 3, clients, permissions and the API conventions: the plan

- **Status:** Accepted (built on 2026-12-12, [As built](#as-built-2026-12-12))
- **Date:** 2026-12-12
- **Related:** [002](002-architecture.md), [005](005-api-contract-and-frontend.md), [006](006-auth-and-permissions.md), [007](007-languages.md), [009](009-tests-and-ci.md), [011](011-roadmap.md#phase-3-clients-permissions-and-the-api-conventions), PHP log 011, 014

The first area, which sets the patterns every later one copies, as it did in the PHP version (PHP log 014). This record is the work list, with what the PHP code showed when read closely, and the choices left.

Already done in Phases 1 and 2:

- the `Client` model with its search text and the person rule;
- the `Permission` and `Role` enums and the role table;
- `UserResource`, the `{"data": …}` wrapper and the 422 body in the user's language;
- `support::search_text` and the validation helpers.

## What gets built

**The clients API,** with the PHP version's checks in the PHP version's order:

| Endpoint | Permission | Answer |
|---|---|---|
| `GET /api/clients` | `clients.view` | a page of `ClientResource`s: `data`, `links`, `meta` |
| `POST /api/clients` | `clients.create` | 201 `{"data": ClientResource}` |
| `GET /api/clients/{client}` | `clients.view` | `{"data": ClientResource}` |
| `PUT /api/clients/{client}` | `clients.update` | `{"data": ClientResource}` |
| `DELETE /api/clients/{client}` | `clients.delete` | 204; the client is archived (`deleted_at`), and history that points to them keeps them |

- **The order of the checks:**
  - the record first: an unknown or archived client is a 404;
  - then the permission: 403 with "This action is unauthorized.", before any validation;
  - then the input: 422.
- **`ClientRequest`:**
  - `type` is `person` or `company`;
  - `name` is required, at most 255 characters;
  - `phone` at most 50, `email` an email address, `address` at most 255, `postal_code` at most 20, `city` at most 100, `notes` at most 5,000.
  - `tax_number` (13 digits) and `vat_number` (12) are checked only for a company, as `exclude_unless:type,company` did. The model already clears them for a person.
  - The field names come from `crm.client`.
- **`ClientResource`:** the eleven columns, `created_at` and `updated_at`. `search_text` and `deleted_at` stay out.

**The shared pieces,** which every later list and form uses:

- **`Paginated<T>`,** Laravel's resource pagination built from the framework's `Paginator`:
  - `data`;
  - `links` (`first`, `last`, `prev`, `next`);
  - `meta` (`current_page`, `from`, `last_page`, `links`, `path`, `per_page`, `to`, `total`).

  The framework's paginator already has the same values and the same window of page links. Only the shape differs. The "Previous" and "Next" labels come from `pagination` in the user's language ("&laquo; Назад"). So `lang/` gains that file, from the PHP version (Serbian) and Laravel (English).
- **The list parameters,** checked as PHP's `$request->validate` checked them, with a 422 in the user's language:
  - `search`, at most 100 characters;
  - `sort` from the resource's list, with a leading `-` for descending;
  - `page` from 1;
  - `per_page` from 1 to 100, 25 by default.

  The framework's `Query<T>` ignores a bad value instead, so the lists validate their query the way the forms validate their body.
- **Search:** each word of `support::search_text::words` must appear in `search_text`.
- **Sorting:** text columns sort with the ICU collation of the request's language (`support::collation`: `sr-Cyrl-x-icu`, `sr-Latn-x-icu`, else `und-x-icu`, as `App\Support\Collation`), then by `id`.
- **Archived rows:**
  - lists leave them out;
  - route binding, which loads any row, is followed by a check that turns an archived one into a 404 before the permission is checked.

**Permissions** ([006](006-auth-and-permissions.md#roles-and-permissions)):

- **Loaded once per request:** the signed-in user's permissions, through their role, in one memoized query (`#[laravel::once]`). `User::has_permission(Permission::ClientsView)` answers from that.
- **`ClientPolicy`** in `src/policies/crm/client.rs`, with PHP's five abilities.
  - Forms authorize through it in `ValidatesRequest::authorize`.
  - The other handlers call `user.authorize(…)`.
- **The permission table** (`tests/permissions.rs`) starts with the five client endpoints against the five roles, as `PermissionsTest` does: 403 exactly when the role lacks the permission. Each later phase adds its rows.

**The API description** ([005](005-api-contract-and-frontend.md#generated-types)):

- **utoipa 6,** with `preserve_order`, as spike S7 tried it:
  - `ToSchema` on `ClientResource`, `ClientRequest`, `ClientType`, `UserResource` and its enums;
  - `#[utoipa::path]` on the five client handlers and on Phase 2's five, with Scramble's operation ids (`clients.index`, `login.store`, `user.language`, …);
  - the four error responses under Scramble's names (`ValidationException`, `AuthenticationException`, `AuthorizationException`, `ModelNotFoundException`).
- **S7's three differences are fixed here:**
  - an `Option` field of a resource is required and nullable (`email: string | null`), while a request's stays optional;
  - properties keep their order;
  - `{"data": …}` refers to its schema instead of inlining it.
- **`api:export`,** a console command that writes the OpenAPI document. What the Makefile does with it is choice 1.

## Choices to agree

1. **The types until parity: compare, don't regenerate ★.**
   - Regenerating `api-schema.ts` from the Rust app now would drop every operation later phases bring, and the Angular app would stop compiling.
   - So `make api-diff` writes the Rust app's types to a temporary file. For each operation, path and schema the Rust app describes, it shows how that block differs from the PHP version's `api-schema.ts`, which stays as it is.
   - Each phase brings its blocks to no difference, or records why. `make api-types` regenerates the file once every operation is in Rust.
   - The alternative is to regenerate now and copy the missing operations over from the PHP file, which is more tooling for the same check.
2. **Status codes as Scramble wrote them ★.**
   - Scramble described `clients.store` as answering 200, although it answers 201. The Angular helper `ApiResponse<'clients.store'>` reads the 200 response.
   - The Rust description says 200 too, so the diff is empty and nothing in Angular changes. After parity it can be corrected together with `api.ts`.
   - The alternative is to describe 201 and change `api.ts` to read 201 as well, an Angular change recorded in [005](005-api-contract-and-frontend.md).
3. **Trusted proxies now ★, not in Phase 10.**
   - `TRUSTED_PROXIES` is read in `src/app.rs`. The dev `.env.example` trusts nginx, which is in the same Docker network.
   - The pagination URLs then say `https://`, as PHP's did. The sign-in limit sees each client's address instead of nginx's ([013](013-phase-2-sign-in-and-languages.md#as-built-2026-12-12)). The HSTS check can see a secure request.
   - Phase 10 sets the production value ([010](010-hosting-and-deployment.md)).
   - The alternative is to wait for Phase 10, and until then development's links say `http://`.
4. **Responses checked against the description in tests ★.**
   - One test helper checks a response body against its operation's schema in the OpenAPI document, with the `jsonschema` crate as a dev-dependency.
   - The client tests and the permission table use it, so an annotation that drifts from the real JSON fails a test. This is the suggestion in [questions](questions.md#suggestions-no-decision-needed-now).
   - The alternative is to leave it as a suggestion and rely on `make api-diff` alone, which compares the description with PHP's but not with our JSON.

## Tests

Ported from the PHP version:

- **`ClientTest`:**
  - adding a person, and a company with its JIB and PDV number;
  - the length checks;
  - no JIB on a person;
  - search in either script, with or without diacritics, by phone and by several words;
  - sorting in the Latin and Cyrillic alphabets;
  - archiving.

  The part of the archiving test that opens the client's work order waits for Phase 5.
- **`PermissionsTest`:** the client rows, against every role.

New:

- the list's `links` and `meta`, with the labels in each language;
- 422s for a bad `sort`, `per_page` or `search`, in the user's language;
- an archived client: a 404 on show, update and delete, and missing from the list;
- the 422 body of `ClientRequest` in Serbian, compared with the PHP validator's output, as in Phase 2.

## Done when

- **`make api-diff` shows no difference** for the ten operations and their schemas, or each difference is recorded.
- **The tests pass,** with `make lint` and `make test`.
- **The client screens work unchanged in the browser,** at 390 px too:
  - list, search and sort;
  - add a person and a company;
  - edit;
  - archive;
  - in Latin as well.

  The tools panel on a client's page waits for Phase 4's `assets.index`.
- **[005](005-api-contract-and-frontend.md) and [006](006-auth-and-permissions.md) get their Phase 3 notes,** and this record an As built.

## As built (2026-12-12)

Everything above. The four choices went as recommended.

**Where it is:**

- **The clients:**
  - `src/http/handlers/crm/clients.rs`, with `ClientFilters` and `ClientRequest`;
  - `src/http/resources/crm/client.rs`;
  - `src/policies/crm/client.rs`;
  - the routes in `src/routes/api/crm.rs`, inside the signed-in group.
- **The shared pieces:**
  - `Paginated<T>` in `src/http/resources/paginated.rs`, made from the framework's paginator serialized as JSON, so the page-link window is the framework's;
  - `support::collation`;
  - `v::check_query` and the integer, `min` and `max` rules for text in `support::validation`;
  - `Active<T>` with the `SoftDeletes` trait in `src/models/soft_deletes.rs`.

  `Bound<Active<Client>>` finds only a client that isn't archived. The binding runs before the input's `authorize`, so an archived client is a 404 before any 403 or 422. That's `find_active` from [002](002-architecture.md), as a binding.
- **Permissions:** `User::has_permission` reads the user's role and its permissions once per request (`#[laravel::once]`). The five abilities of `ClientPolicy` are async.
- **The description:**
  - `src/http/openapi.rs` (`ApiDoc`, the four error responses);
  - `api:export` in `src/console/`;
  - `make api-diff`, which runs `frontend/scripts/api-diff.mjs`.
- **`TRUSTED_PROXIES`:** `src/config/proxies.rs`, read in `src/app.rs`. `.env.example` sets `*` for Docker, and Phase 10 sets production's value ([010](010-hosting-and-deployment.md)).

**Checked:**

- **`make api-diff`: all 28 blocks match the PHP version's types.**
  - 7 paths and 9 operations: the five client operations and Phase 2's `login.store`, `logout`, `user-password.update`, `user.language`, and `GET /user`;
  - 8 schemas: `ClientRequest`, `ClientResource`, `ClientType`, `LoginRequest`, `UserResource`, `Language`, `Role`, `Permission`;
  - the 4 error responses.
- **Tests:**
  - `tests/clients.rs` (12) ports `ClientTest` with the new cases;
  - `tests/permissions.rs` runs the client rows against the five roles.

  The 422 bodies are compared with the PHP validator's output, run from the PHP repository as in Phase 2. Every successful response in both files is checked against its description (choice 4). A wrong annotation was tried once, to see the check fail. 73 Rust tests and the 40 Vitest specs pass, and clippy and rustfmt are clean.
- **In Chrome at 390 px, as the imported `admin`:**
  - the list (88 clients), search, sorting, a person and a company added, the company edited, the person archived and then not found;
  - the list in Latin, sorted in the Latin alphabet;
  - no sideways scroll.

  The client page's tools panel answers 404 until Phase 4, and the dashboard's summary until Phase 5.

**Different from the plan or from the PHP version:**

- **Doc comments aren't compared.** `make api-diff` compares the types with the comments taken out.
  - Their wording follows each codebase's comments: "PHP log 014" against "ideas/014".
  - Scramble also wrote schema titles, `Format:` notes, and a table of the permissions from the PHP enum's docblocks.
  - Nothing in Angular reads them.
- **The description repeats Scramble's mistakes where the types depend on them:**
  - `clients.store` is described as 200 (choice 2);
  - `logout` and `user-password.update` as 200 with an empty object, and the second without a request body, although they answer 204 and `""`;
  - `login.store` as 200 with any JSON, and `remember` as a string.

  All of this is corrected with `api.ts` after parity. The response check is applied to the client endpoints, whose descriptions are true.
- **`GET /user` has no operation id,** because Scramble saw a closure route without a name. A modifier in `ApiDoc` removes the id utoipa gives every operation.
- **The `{"data": …}` wrapper and `Paginated<T>` have hand-written schemas** that refer to the record's schema, as Scramble's did. utoipa's derive copied it in, as spike S7 found.
  - utoipa describes a generic body through its hidden `ComposeSchema` trait, so the two implement that.
  - utoipa is pinned exactly at 6.0.0, as the framework is.
- **The list query is read as text.** `ClientFilters` takes every parameter as a string, so a bad value reaches `v::check_query` and gets PHP's 422 instead of being dropped. `page` and `per_page` are described as integers.
- **A 404 says `Not Found`,** where PHP said "No query results for model [App\Models\Crm\Client] 999". The SPA shows its own text.
- **Email addresses are checked by the framework's `email` rule,** not by Laravel's RFC validator. They can disagree on unusual addresses. The SPA checks the same field with Angular's validator first.

**Left for later:**

- `ClientTest`'s check that an archived client stays on their work order: Phase 5.
- `make api-types` regenerates `api-schema.ts` once every operation is in Rust. Until then, `make api-diff` covers each phase's operations.
