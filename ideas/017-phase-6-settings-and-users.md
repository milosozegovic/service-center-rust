# 017: Phase 6, settings and users: the plan

- **Status:** Accepted (2026-12-12, with the recommended choices: the user asked for the phase to be done in full); built on 2026-12-12 ([As built](#as-built-2026-12-12))
- **Date:** 2026-12-12
- **Related:** [006](006-auth-and-permissions.md), [011](011-roadmap.md#phase-6-settings-and-users), [015](015-phase-4-tools-and-custom-fields.md), [016](016-phase-5-work-orders.md), PHP log 011, 017

The settings screens and the users. The tool type and field settings came in Phase 4. The diagnostic fee's and the intake slip's settings come with Phases 8 and 9.

## What gets built

| Endpoint | Permission | Does |
|---|---|---|
| `GET`, `PUT /api/settings/business` | `settings.manage` | the business's name, contact details, tax numbers and VAT; a new rate, or joining or leaving the VAT system, reprices the items |
| `GET /api/locations` | anyone signed in | every location in order, archived ones included |
| `POST /api/locations`, `PUT /api/locations/{location}`, `PUT /api/locations/order` | `settings.manage` | add, edit, archive or restore, order; one active location stays |
| `POST /api/work-order-statuses`, `PUT /api/work-order-statuses/{work_order_status}`, `PUT /api/work-order-statuses/order` | `settings.manage` | add, edit, archive or restore, order; one active `received` status stays |
| `GET`, `PUT /api/settings/work-order-numbering` | `settings.manage` | the prefix, yearly numbering and the next number, with a preview; the same lock intake takes |
| `GET`, `POST /api/users`, `PUT /api/users/{user}` | `users.manage` | the users by name in the request's alphabet; add, edit, new password, deactivate or reactivate |

**The rules the PHP version kept:**

- **Names compared as search compares them,** for locations and statuses (`UniqueName`, as in Phase 4).
- **The last active location, the last active `received` status, and the last active owner** can't be archived, moved away or deactivated. Each answer names the field it's about, with the PHP version's message.
- **Users:**
  - a username or an email, or both, unique in any case. Usernames are letters, digits, `-` and `_`, ASCII only;
  - a password of at least 8 characters for a new user;
  - one role;
  - you can't deactivate yourself, or set your own password on this screen.
- **A new password, or deactivation, ends the user's other sessions.** The framework's session fingerprint of the password hash does the first, and `ensure_user_is_active` the second.
- **The numbering prefix** may hold letters, digits and `- / . _`, at most 10. The next number is 1 to 9,999,999. A yearly number continues from it this year.

**Also:**

- **`RepriceItems`:** after a VAT change, the amounts that weren't typed follow the new rate (two SQL statements).
- **The resources:** `BusinessProfileResource`, `LocationResource`, `UserAccountResource`, `WorkOrderNumberingResource`, and `WorkOrderStatusResource` from Phase 5.
- **The permission table** gains the settings and users rows, and "anyone signed in reads the locations".
- **The API description** gains the 17 operations, and `make api-diff` must show no difference.
- **New validation helpers** where the framework has none or words them otherwise:
  - ASCII `alpha_dash`;
  - `required_without`;
  - `regex` with the PHP message;
  - numeric `min` and `max` for decimals;
  - `decimal:0,2`.

## Choices

1. **Repricing comes forward ★.** `RepriceItems` belongs to Phase 7's inventory. It's two statements, and without it a VAT change here would leave item prices behind. The alternative is to refuse VAT changes until Phase 7.
2. **The Playwright specs:**
   - ★ `sign-in` and `language` pass now, since they need only `POST /api/users`.
   - `technician` also creates an item and receives stock, so it moves to Phase 7.

## Tests

Ported:

- **`UsersTest`:**
  - adding a user who can sign in;
  - a username or an email, unique in any case, in the right characters;
  - a new password;
  - deactivating and reactivating;
  - not yourself;
  - the last owner.
- **`LocationsAndStatusesTest`:** names taken in either script, the last active location, the last received status.
- **`NumberingTest`'s** two numbering-screen tests.
- **`RepriceTest`.**
- **`PermissionsTest`'s** settings and users rows, and anyone reading the locations.

New:

- the sessions that end after a new password or deactivation;
- the business profile, its defaults and its 422 body;
- ordering locations and statuses;
- the 422 bodies compared with the PHP validator's.

## Done when

- **`make api-diff`** shows no difference for Phases 2 to 6.
- **The tests pass,** with `make lint` and `make test`.
- **Playwright:** `sign-in` and `language` pass in full.
- **The settings screens work in the browser,** at 390 px too: business, locations, statuses, numbering and users. The work-order settings' diagnostic fee and intake slip sections wait for Phases 8 and 9.
- **This record gets an As built,** and [011](011-roadmap.md) its notes.

## As built (2026-12-12)

Everything above, with both recommended choices.

**Where it is:**

- **The handlers:**
  - `src/http/handlers/core/`: `business_profile`, `locations`, `users`;
  - `src/http/handlers/work/`: `work_order_numbering`, and `work_order_statuses` with store, update and order.

  The routes are in `src/routes/api/core.rs` and `work.rs`.
- **The resources:**
  - `src/http/resources/core/`: `BusinessProfileResource`, `LocationResource`, `UserAccountResource`;
  - `src/http/resources/work/`: `WorkOrderNumberingResource`.
- **The rest:**
  - `actions::inventory::reprice_items`;
  - `Setting::write`;
  - `User::with_role` and `primary_role`;
  - `UserPolicy`;
  - `StatusColor::ALL`.
- **The validation helpers:**
  - `unique`, `values_of`, `decimal_places`, `alpha_dash_ascii`, `required_without` and `regex`;
  - `refuse`, which adds a PHP after-validation check as a field's error;
  - the number rules now also read JSON numbers.

**Checked:**

- **`make api-diff`: all 109 blocks match.** Nothing is left from Phases 2 to 6.
- **Tests:**
  - `tests/users.rs` (8) ports `UsersTest`. It adds the session that ends after a new password, the list sorted in the alphabet, and the 422 bodies in the three languages;
  - `tests/settings.rs` (12) ports `RepriceTest`, `LocationsAndStatusesTest` and `NumberingTest`'s two screen tests. It adds the business profile, the ordering, and the 422 bodies;
  - the permission table has its 27 rows, and every role reads the locations.

  The 422 bodies are compared with the PHP validator's output, from the PHP repository, read-only, against `php_reference`. 139 Rust tests and the 40 Vitest specs pass, and clippy and rustfmt are clean.
- **Playwright:** `sign-in` and `language` pass in full.
- **In Chrome at 390 px, as the imported `admin`:**
  - the business profile saved;
  - a location added in its dialog;
  - the numbering saved, with its preview;
  - the statuses listed;
  - a user added in the drawer;
  - the work-order form's location select filled;
  - no sideways scroll.

**Found while building:**

- **The permission table had only Phase 3's 5 rows.** Phases 4 and 5 added the setup for tools and work orders, but their rows never landed, although 015 and 016 said they did. All 27 rows pass now, and both records say what happened.
- **PHP ran its after-validation checks in two ways:**
  - For locations and statuses, the checks ran even when a rule had failed, so `refuse` adds them alongside the rules' errors.
  - The users form returned early when a rule had failed, so its checks run in the handler with `invalid!`, after `Valid` has passed.
- **PHP skips `exists` and `unique` once an earlier rule has failed for the same field.** The location order's 422 for `[999999, 999999]` shows only `distinct`, as PHP's did.
- **`decimal:0,2` also refuses what isn't a number,** so `"abc"` gets both `numeric`'s and `decimal`'s messages, as in PHP.
- **The business setting keeps `vat_rate` as a JSON number,** as PHP's `+ 0` did: `17` stays an integer and `"17.5"` becomes `17.5`.

**Corrected later:** an edit that left out a location's address or phone cleared it, where PHP's `fill` kept it. Phase 7 fixed it ([018](018-phase-7-inventory.md#as-built-2026-12-12)).

**Left for later:**

- `GET`/`PUT /api/settings/diagnostic-fee` and `/api/settings/intake-slip` come with Phases 8 and 9. Until then the work-order settings page shows an error toast for each, and its other sections work.
- The `technician` Playwright spec creates an item and receives stock, so it counts in Phase 7 (choice 2).
