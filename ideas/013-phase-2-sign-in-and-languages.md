# 013: Phase 2, the shell, sign-in and languages: the plan

- **Status:** Accepted (built on 2026-12-12, [As built](#as-built-2026-12-12))
- **Date:** 2026-12-09
- **Related:** [005](005-api-contract-and-frontend.md), [006](006-auth-and-permissions.md) (the decisions this phase builds), [007](007-languages.md), [011](011-roadmap.md#phase-2-the-shell-sign-in-and-languages), PHP log 006, 011, 017, 022

[006](006-auth-and-permissions.md) and [007](007-languages.md) decide how sign-in and languages work. This record is the work list for building them, with what the PHP code showed when read closely, and the few choices left.

Already done in Phases 0 and 1:

- the shell with its injected config, `/login`, the CSRF-cookie route and JSON errors under `/api`;
- the `User` model with its nullable email and username, its role, and lowercasing;
- `Language`, `support::serbian_latin`, and a PHP password checked with `hash::check` on imported data.

## What gets built

**The endpoints,** with the PHP version's requests and answers:

| Endpoint | Request | Answer |
|---|---|---|
| `POST /api/login` | `login`, `password`, `remember` | 200 `{"two_factor": false}`, as Fortify answered (006 said 204, which was wrong; the SPA ignores the body either way) |
| `POST /api/logout` | | 204 |
| `GET /api/user` | | `{"data": UserResource}` |
| `PUT /api/user/password` | `current_password`, `password`, `password_confirmation` | 200, with Fortify's empty JSON string as the body |
| `PUT /api/user/language` | `language` | `{"data": UserResource}` |

- **Signing in** follows Fortify's flow as the PHP version configured it:
  - `login` lowercased and matched against `username` or `email`;
  - a deactivated user gets the same answer as a wrong password: 422 with `auth.failed` on `login`;
  - then `auth.login(&user).remember(remember)`.
- **The throttle** allows 5 requests a minute per lowercased login and IP address, then answers 429 (choice 3).
- **`UserResource`** returns `id`, `name`, `username`, `email`, `language`, `roles` and `permissions`.
  - `language` is the user's, while the installation still offers it, or else the installation's.
  - Permissions are in the enum's order.
- **Changing your password** checks the current one (with PHP's message for a mismatch), requires 8 characters and a confirmation, then calls `auth.update_password`. Your session continues, and your other sessions and remember-me cookies end.
- **The language** must be one of `APP_LANGUAGES`, read loosely as PHP's `Language::enabled()` did: trimmed, with unknown codes dropped.

**Middleware,** ported from `app/Http/Middleware` and `bootstrap/app.php`:

- **`ensure_user_is_active`,** on the `web` and `api` groups.
  - A user deactivated while signed in is signed out on their next request.
  - `/api` answers 401; the shell renders as signed out.
- **`set_language`,** on both groups: the request's language, from the signed-in user or `APP_LOCALE`, kept for the rest of the request (a task-local or the request context). `t()`, the validation rules and the shell read it.
- **`security_headers`,** first on every response, error pages included:
  - `X-Content-Type-Options: nosniff`;
  - `X-Frame-Options: DENY`;
  - `Referrer-Policy: same-origin`;
  - `X-Robots-Tag: noindex, nofollow`;
  - HSTS on secure requests in production.

**The shell's config** gets its real values:

- the business's `name`, `vat_payer` and `vat_rate` through `Setting::read("business")`, with the PHP version's defaults;
- `locale` as the request's language;
- `user` as `UserResource` or `null`;
- `Cache-Control: no-store, private`, as PHP's response had.

**Languages ([007](007-languages.md)):**

- **`support::lang`:**
  - `t("core.user.name")` with Laravel's placeholders;
  - the request's language, falling back to Cyrillic for a missing key;
  - the files compiled into the binary.
- **The files:** `lang/sr-Cyrl/*.json` and `lang/en/*.json`, converted once from the PHP version's `lang/` at `dd0b4df`, by a script that runs PHP on the files.
  - The app's own files: `auth`, `core`, `crm`, `inventory`, `work`, `documents`, `errors`.
  - The strings the app uses from `sr_Cyrl.json`: the "(и још :count грешака)" summary, and the current-password mismatch.
  - `validation`.
  - Laravel's own `actions`, `http-statuses`, `pagination` and `passwords` files aren't used by the app, so they don't come along.
- **Latin is derived when the files load,** except for the validation messages (choice 1).
  - Converted, the app's own Latin files come out exactly as PHP's: 0 differences in 148 strings.
- **Validation messages in the request's language,** as spike S5 showed:
  - rules built in `ValidatesRequest::rules` through small helpers that attach the translated message, and translated field names;
  - an `InvalidInput` renderer for the summary line.

  Phase 2 adds the helpers its own forms need: `required`, `string`, `min`, `confirmed`, `current_password` and a language from the list. Each later phase adds its own.

**Also:**

- **Review the routes nobody asked for,** starting with the framework's `GET|POST /_workflow/resume` ([011](011-roadmap.md#phase-0-as-built-2026-12-08)). Turn them off if the framework allows it; otherwise record what they expose.
- **The Angular comments that name Fortify, Sanctum or `SetLanguage`** point to the Rust modules ([005](005-api-contract-and-frontend.md#as-built-2026-12-08)). No other frontend change is expected.
- **The JSON texts of 401, 404, 419 and 429** are compared with the PHP version's. The SPA shows its own text for each status, so differences are recorded, not chased.
- **The OpenAPI annotations for these five operations** come in Phase 3, which sets up `make api-types`.

## Choices to agree

1. **Latin validation messages: PHP's, as they are ★.**
   - The PHP version's Latin validation messages are laravel-lang's own Latin file, not a conversion of the Cyrillic one, and 121 of its 264 messages are worded differently. For example, "Polje :attribute je neispravno." where conversion gives "Polje :attribute je nevažeće.".
   - For parity, `lang/sr-Latn/validation.json` keeps PHP's file, while everything else is derived.
   - The alternative is to derive these too, as the rule "Serbian written once, Latin derived" would have it: one wording in both scripts, different from what Latin users see today.
   - Not kept as it is: laravel-lang's Latin JSON file, which has the summary in capitals ("(I JOŠ :count GREŠAKA)"). The summary is derived instead, which fixes it.
2. **English messages: Laravel's own English files ★,** copied from Laravel 13 at the PHP version's lock, for `validation` and `auth`. Then "The name field is required." reads exactly as before.
   - 111 of Laravel's 138 English messages appear word for word in Laravel Rust. The rest are worded differently or missing.
   - The helpers attach a message in every language anyway, so English comes from files like the others.
3. **The throttle counts every sign-in attempt ★,** as PHP's `throttle:login` route middleware did. Five successful sign-ins in a minute from one address are refused too. Laravel Rust's docs count only failures, which would be friendlier and is the alternative.
4. **Playwright: what passes in Phase 2.**
   - The `sign-in` spec's second test and the `language` spec create their users with `POST /api/users`, which is Phase 6's. `phone` opens pages whose APIs come in Phases 3 to 7.
   - **★ In Phase 2:** the owner's sign-in (`auth.setup.ts`) and "a wrong password is refused" pass. Signing in and out, the return URL and the language switch get a check in the browser, at 390 px too.
   - The other tests then pass in the phases that bring their endpoints: `sign-in` and `language` in 6, `phone` in 7. [011](011-roadmap.md)'s done-when lists change to say so.
   - The alternative is to bring `POST /api/users` forward from Phase 6, with the `users.manage` check, so the specs pass now.
5. **Ports for the browser.** Another stack on this machine holds port 443.
   - ★ Set `HTTP_PORT=8080` and `HTTPS_PORT=8443` in this project's `.env`, which isn't committed; the app is then at `https://service-center-rust.localhost:8443`. Playwright isn't affected: it reaches nginx inside Docker.
   - Or stop the other stack while checking.

## Tests

Ported from the PHP version:

- **`SignInTest`:** username or email in any case, a wrong password, a deactivated user, the limit, `/api/user` with roles and permissions, signing out, and deactivation while signed in.
- **`LanguageTest`:**
  - the default, saving each language, refusing unknown ones, and the "without English" cases;
  - the messages in each language. PHP probed them with `POST /api/items` and `POST /api/clients`, which don't exist yet, so these use `PUT /api/user/password` until those phases.
- **`SpaShellTest`:** signed out in the default language, signed in in the user's language, and a business name that can't close the script tag.

New, since the PHP version had them only through Sanctum's tests:

- changing your password keeps your session and ends another one;
- the remember-me cookie signs a user back in;
- the security headers;
- the 422 summary line in each language.

## Done when

- **The ported tests and the new ones pass,** with `make lint` and `make test`.
- **A user imported from the PHP database signs in in the browser** with their old password, and changes their language and password.
- **The Playwright tests of choice 4 pass,** and the browser check is done, at 390 px too.
- **[006](006-auth-and-permissions.md) and [007](007-languages.md) get an As built,** and the routes review is recorded.

## As built (2026-12-12)

Everything above. Choices 1 to 4 went as recommended. Choice 5 wasn't needed: the other stack had stopped, and this one runs on 80 and 443 again.

**Where it is:**

- **The endpoints:** `src/http/handlers/core/` (`sessions`, `current_user`, `user_passwords`, `user_languages`), routed in `src/routes/api.rs`.
  - `POST /api/login` has the framework's `RedirectIfAuthenticated`, as Fortify's route had `guest`: a signed-in user gets a 302 to `/`.
  - The other four sit behind `Authenticate`.
- **`UserResource` and `{"data": …}`:** `src/http/resources/`.
- **The middleware:** `src/http/middleware/`, registered in `src/app.rs`.
  - `security_headers` replaces the framework's own `SecurityHeaders`, which sent `X-Frame-Options: SAMEORIGIN`. It's prepended globally.
  - `ensure_user_is_active` and `set_language` come last in both groups, after the session.
- **The texts:** `support::lang`, the files in `lang/`.
  - Made by running PHP once on the PHP version's `lang/` at `dd0b4df` (`json_encode` of each array, pretty-printed).
  - The English `auth` and `validation` files are Laravel 13's, from the PHP version's `vendor/`.
  - `lang/sr-Cyrl.json` holds the three sentences the app uses.
  - The request's language is a hidden value in the request's context.
- **The validation helpers:** `support::validation`.
  - The helpers: `required`, `min_length`, `confirmed`, `current_password`, `enum_value` and `one_of`.
  - Field names: `attribute` and `attribute_in`.
  - The 422 body is rebuilt by a renderer for `InvalidInput` in `src/app.rs`.

**Checked:**

- **PHP's own bodies.** PHP's validator ran in each locale, from the PHP repository without changing it, on the password, sign-in and language forms. The tests compare our 422 bodies with its output word for word, apart from the two Latin differences below.
- **Tests:**
  - `tests/sign_in.rs` (14) and `tests/languages.rs` (8) port `SignInTest` and `LanguageTest`, with the new tests of the plan;
  - `tests/shell.rs` ports `SpaShellTest` and adds the security headers;
  - `support::lang` has 5 unit tests.

  60 Rust tests and the 40 Vitest specs pass. Clippy and rustfmt are clean.
- **Playwright:** `auth.setup.ts` and "a wrong password is refused" pass (choice 4).
  - The `phone` spec passes too, but on pages whose lists are empty, since their APIs come in Phases 3 to 7.
  - It counts in Phase 7, once the lists have rows.
- **In Chrome at 390 px, as the imported `admin` with their PHP password:**
  - `/clients` sent to `/login?returnUrl=%2Fclients`, and signing in (typed `ADMIN`) came back to `/clients`, with no sideways scroll;
  - switching to Latin reloaded the page in Latin, and the shell's locale was `sr-Latn`;
  - a wrong current password showed "Uneli ste lozinku koja se ne poklapa sa Vašom lozinkom." under its field;
  - the password changed and changed back;
  - signing out led to `/login`, and `/dashboard` then to `/login?returnUrl=%2Fdashboard`.

**What the framework's source showed:**

- **A field that doesn't decode gets the framework's English message,** before `rules()` runs, and that request's runtime rules are dropped.
  - A field that doesn't decode is a missing non-`Option` field, text in a number field, or an unknown enum value.
  - So the inputs declare their fields as `Option<…>` and add `required` themselves.
  - A value of the wrong type keeps the English message, which the SPA never triggers. Later phases follow the same pattern.
- **Laravel's message bag dropped a field's repeated message.** In English, `enum` and `in` both read "The selected language is invalid.", so PHP answered with one message where Serbian has two. `without_repeats` does the same.
- **No plural rule was needed.** PHP's plural rules didn't know `sr_Cyrl`, so Serbian always took the first form, "(и још :count грешака)".
- **Field names come from `validation.attributes` first, as in Laravel.** So `login` is "Пријавите се", as laravel-lang named it: "Поље Пријавите се је обавезно." The PHP version sent the same.
- **Two pieces are private in 0.2.0:** the guard's `unauthenticated()` and `hash::check_login`, which takes as long for an unknown user.
  - `ensure_user_is_active` answers with `abort_with(401, "Unauthenticated.")`, the same body.
  - The sign-in checks the password only when the user exists, as PHP did.
- **The throttle is the framework's token bucket.** After five attempts, one more is allowed every 12 seconds, not after PHP's fixed minute.
- **The routes nobody asked for:** `GET|POST /_workflow/resume`.
  - The framework mounts it unconditionally (`foundation/mod.rs`), with no setting to turn it off.
  - It answers 403 to any request whose URL isn't signed with `APP_KEY`, and the app never signs one, since it has no workflows.
  - The 403 comes as the framework's English HTML page. Nothing else is registered.

**Different from the PHP version:**

- **Latin's summary and current-password mismatch are derived,** so they read "(i još 1 grešaka)" and "Uneli ste lozinku…" where laravel-lang's Latin JSON had them in capitals ("(I JOŠ 1 GREŠAKA)").
- **Permissions are ordered by id,** which is what spatie's `getAllPermissions` did, not by the enum's order as planned. On every installation so far the two orders are the same, and a test checks it.
- **Direct permissions (`core.model_has_permissions`) aren't read.** Nothing in either version grants them.
- **The JSON error texts:**
  - 401 `Unauthenticated.`, 419 `CSRF token mismatch.` and 429 `Too Many Attempts.` are PHP's.
  - A 404 under `/api` says `Not Found` where PHP said "The route api/… could not be found.". The SPA shows its own text for each, so this stays.

**Left for later:**

- **The client's address needs `TRUSTED_PROXIES`** ([010](010-hosting-and-deployment.md)), which Phase 10 sets.
  - Behind nginx, every request comes from nginx's address.
  - So in development the limit is per login, whatever the address.
  - The HSTS header, which needs to know the request was secure, waits on the same setting.
- **The OpenAPI annotations** for the five operations come with Phase 3's `make api-types`, as planned.
- **The other Playwright tests:** `sign-in`'s second test and `language` pass in Phase 6, with `POST /api/users`, and `phone` in Phase 7 ([011](011-roadmap.md)).
