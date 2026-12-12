# 006: Sign-in, sessions, roles and permissions

- **Status:** Proposed. Sessions and sign-in built in Phase 2 ([As built](#as-built-2026-12-12)); roles and permission checks come in Phase 3.
- **Date:** 2026-12-07
- **Related:** [002](002-architecture.md), [003](003-database-and-migrations.md), [005](005-api-contract-and-frontend.md), PHP log 002, 011, 014, 017

The PHP version gets sign-in from Fortify, the session API from Sanctum and roles from spatie/laravel-permission. Laravel Rust has its own session guard, password hashing, remember-me, CSRF protection, rate limiting and policies, but no roles or permissions, no Fortify-style endpoints, and no built-in sign-in throttle. The behavior stays the same (PHP log 011, 017); the code behind it is ours.

## Sessions and CSRF

- **One origin, one session cookie,** no tokens in the browser, no CORS, as before.
- **The `/api` routes run in Laravel Rust's `web` middleware group:** encrypted cookies, the session, CSRF protection. The framework's `api` group is stateless, like an API that Sanctum doesn't treat as stateful, so it isn't used. The SPA's API is a session API, as it was with Sanctum's `statefulApi()`.
- **CSRF, as Laravel Rust's source has it:**
  - The token goes in an `XSRF-TOKEN` cookie, encrypted like every cookie but not `HttpOnly`, so the SPA can read it.
  - It's accepted back in `X-XSRF-TOKEN` and decrypted there. These are the names Angular's `HttpClient` uses by default, and Angular only echoes the value.
  - `XSRF-TOKEN` must not be added to the unencrypted-cookie list, or the decryption fails.
  - A same-origin request (`Sec-Fetch-Site: same-origin`) passes even before the token is checked. A mismatch is a 419.
  - `GET /api/csrf-cookie` answers 204 with a fresh cookie, for the SPA's retry after a 419 ([005](005-api-contract-and-frontend.md#what-changes-in-the-angular-app)).
- **JSON answers:** Laravel Rust treats a request as wanting JSON when the first type in its `Accept` header is JSON. Angular sends `application/json, text/plain, */*` by default, so errors under `/api` come back as JSON without a header of our own.
- **Lifetimes, as decided in the PHP version:**
  - the session lasts 30 days without activity (`SESSION_LIFETIME=43200`, in minutes), restarting with each request;
  - "remember me" is a 400-day cookie that signs the user back in after the session has expired.
- **Sessions are stored in the database** (`SESSION_DRIVER=database`). The framework's default is `cookie`, so it's set explicitly.
- **"Remember me"** is Laravel Rust's `remember_web` cookie. It holds the user, a token stored in `users.remember_token` (the same `varchar(100)` column), and a fingerprint of the password hash, so a new password ends it.
- **Signed-out requests:**
  - under `/api`, a JSON 401 (`{"message": "Unauthenticated."}`);
  - on `/documents/…` (PDFs opened in a tab), a redirect to `/login`, which is the route marked as the framework's login page ([002](002-architecture.md#how-the-spa-is-served)).

The source agrees with every piece of this. Spike S4 runs it with the real Angular app before anything depends on it.

## Signing in

**`POST /api/login`** with `{login, password, remember}`, as before:

1. **Throttle:** at most 5 attempts a minute per login and IP address, as Fortify did. Laravel Rust has no built-in throttle for sign-in, but its `rate_limit` module does exactly this with `Limit::per_minute(5)` keyed on `login:{login}|{ip}`. Over the limit: 429.
2. **Find the user:** `login` is lowercased, then matched against `email` or `username`. Both are stored lowercase, as before. A deactivated user is treated as unknown.
3. **Check the password** with `hash::check`.
   - Laravel Rust's `attempt()` matches a single login column and reports failures on that field (`email`).
   - So this is the flow its docs describe for custom sign-in: find the user ourselves, check the password, then `auth.login(&user).remember(remember)`.
4. **Sign in** with "remember me" as asked, and regenerate the session id.

- **A wrong login or password** answers 422 with the message on `login`. The SPA shows its own text for 422 and 429, as before.
- **The answer is 204.** The SPA ignores the body and loads `/api/user` next.
- **Passwords from the PHP database work as they are.** Laravel Rust's `hash::check` accepts PHP's `$2y$` bcrypt hashes (and `$2a$`/`$2b$`), and `hash::make` writes `$2y$` too. At the same cost, 12, nothing is rehashed. Spike S3 signs in once with a PHP-made hash to confirm it.

**Also:**

| Endpoint | Does |
|---|---|
| `POST /api/logout` | ends the session and the remember-me cookie; 204 |
| `GET /api/user` | `UserResource`: `id`, `name`, `username`, `email`, `language`, `roles`, `permissions` |
| `PUT /api/user/password` | `current_password`, `password`, `password_confirmation`; at least 8 characters, as Laravel's default rule. Your own session continues and your other sessions end; Laravel Rust's session fingerprint of the password hash does this, as Sanctum's `AuthenticateSession` did in the PHP version |
| `PUT /api/user/language` | `sr-Cyrl`, `sr-Latn` or `en` (only the languages in `APP_LANGUAGES`) |

- **Not ported, because nothing uses them:** Fortify's profile update, password confirmation, and the forgot/reset password endpoints. They appear in the PHP version's generated types without being called. Password reset comes back with email ([011](011-roadmap.md#after-parity)), on Laravel Rust's `Passwords<User>`.

## Middleware

Ours, on the `web` group, ported from `app/Http/Middleware`:

- **`ensure_user_is_active`:** a deactivated user is signed out on their next request and gets 401.
- **`set_language`:** the request's language, from the user or the default ([007](007-languages.md)).
- **`security_headers`:** the production headers ([010](010-hosting-and-deployment.md#production-settings)).
- **`maintenance`:** 503 while an update runs ([010](010-hosting-and-deployment.md#installing-and-updating)). Laravel Rust's docs show no `down`/`up` commands, so this is likely ours: a flag file in `storage/` and two console commands.

## Roles and permissions

Unchanged rules (PHP log 011, 014–019):

- the five fixed roles, `owner`, `manager`, `front_desk`, `technician` and `accountant`, one per user;
- `<area>.<action>` permissions;
- each role's list in code;
- a sync that applies the lists, run by the role seeder and by a migration whenever a list changes.

**In Rust:**

- **`enums::core::Role` and `Permission`** with the same values. `Role::permissions()` returns the same lists as `App\Enums\Core\Role::permissions()`. A unit test compares them with a copy of the PHP table, so nothing is lost while porting.
- **The tables are spatie's, kept as they are** ([003](003-database-and-migrations.md#decision)):
  - `core.permissions` and `core.roles` with `guard_name = 'web'`;
  - `core.role_has_permissions`;
  - `core.model_has_roles` with `model_type = 'App\Models\User'`, a constant in our code.

  Imported data then needs no change. After parity, `core.model_has_roles` could become a plain `role` column on `users`; that's in [questions](questions.md#deferred-and-to-confirm).
- **`sync_role_permissions()`** upserts every permission and role, and gives each role exactly its list, in one transaction. It's idempotent.
- **Checking a permission:**
  - The signed-in user's permissions are loaded once per request, in the same query as the user.
  - `user.can(Permission::ClientsCreate)` answers from that.
  - Laravel Rust's **policies** (`#[policy] impl ClientPolicy { … }`) express each area's rules on top, as the PHP policies did. The two PHP gates (`manage-settings`, `manage-users`) become policies with a single permission check.
  - Handlers check through the policy before doing anything, either on the input struct (`#[validate(authorize(…))]`) or with `user.authorize(…)`. A refusal is a JSON 403.
- **`UserResource`** sends the role and permission values, so the SPA's `AuthService.can()`, `permissionGuard` and hidden buttons work as before. As before, only the API's check protects anything.
- **Who can be assigned work orders:** active owners, managers and technicians, as a query used by the assignee list and by validation.

## Tests

Ported from the PHP version:

- `SignInTest`: username or email, wrong password, a deactivated user, sign-out, the 5-a-minute limit;
- the shell's config for a signed-in and a signed-out user;
- password changes keeping your own session and ending the others;
- the **permission table**: every role against every endpoint, the PHP version's 5 × 45 cases, growing with each phase ([009](009-tests-and-ci.md)).

## As built (2026-12-12)

Phase 2 built the sessions, sign-in and middleware parts, as [013](013-phase-2-sign-in-and-languages.md#as-built-2026-12-12) records. Different from the above:

- **`POST /api/login` answers 200 `{"two_factor": false}`,** as Fortify did, not 204.
- **The throttle counts every attempt,** as Fortify's `throttle:login` did, with `rate_limit::attempt` before the input is validated.
- **The password is checked with `hash::check`,** and only when the user exists, as PHP did. The framework's `check_login`, which takes as long for an unknown user, isn't public in 0.2.0.
- **The middleware live in `src/http/middleware/`:**
  - `security_headers` replaces the framework's own `SecurityHeaders`;
  - `ensure_user_is_active` and `set_language` run in both groups.

  `maintenance` waits for Phase 10, with the update commands.
- **`UserResource` lists permissions by id,** as spatie did.
- **Phase 3** ([014](014-phase-3-clients-and-api-conventions.md#as-built-2026-12-12)):
  - `User::has_permission` reads the role's permissions once per request, in a separate memoized lookup rather than the user's query;
  - policies are async and check through it;
  - `tests/permissions.rs` is the permission table, with the client rows so far.
- **Still to come:** the assignee query (Phase 5).
