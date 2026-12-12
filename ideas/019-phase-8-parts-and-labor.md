# 019: Phase 8, parts and labor on work orders: the plan

- **Status:** Accepted (2026-12-12, with the recommended choices: the user asked for the phase to be done in full); built on 2026-12-13 ([As built](#as-built-2026-12-13))
- **Date:** 2026-12-12
- **Related:** [011](011-roadmap.md#phase-8-parts-and-labor-on-work-orders), [016](016-phase-5-work-orders.md), [018](018-phase-7-inventory.md), PHP log 019

What a repair costs: the parts and labor on a work order, and the diagnostic fee. Phase 5 already reads all of it: the work order's lines, fee and totals, the dashboard's ordered parts, and stock following the status (`SyncOrderStock`). Phase 7 brought what's reserved and the parts that arrive with a receipt. This phase adds the endpoints that write them.

## What gets built

| Endpoint | Permission | Does |
|---|---|---|
| `POST /api/work-orders/{work_order}/lines` | `work_orders.update` | add a part or labor; a part on a done work order leaves stock at once |
| `PUT /api/work-orders/{work_order}/lines/{line}` | `work_orders.update` | change the quantity, price, description or "ordered" marker; stock follows the quantity |
| `DELETE /api/work-orders/{work_order}/lines/{line}` | `work_orders.update` | remove a line; what it took from stock goes back |
| `PUT /api/work-orders/{work_order}/diagnostic-fee` | `work_orders.update` | charge the fee, waive it, or leave it automatic |
| `GET`, `PUT /api/settings/diagnostic-fee` | `settings.manage` | whether new work orders get the fee, and its price |

Each work-order endpoint answers with the whole work order, since its totals and the automatic fee change with it.

**The rules the PHP version kept:**

- **A line keeps the VAT rate it was added with.** Its price is typed with or without VAT, and the other amount is derived at that rate.
- **A part's item can't change,** and archived items can't be added. Labor needs a description.
- **"Ordered"** keeps the date it was first set. Clearing it also clears the expected and arrived dates.
- **A line from another work order is a 404,** as PHP's scoped binding answered.
- **The fee:**
  - it's copied at intake, so a later change of the setting leaves open work orders alone;
  - left automatic, it's charged while the work order has no lines;
  - charging it on a work order taken in without one copies today's setting, and is refused while the setting is off.
- **The setting** stores the price as typed, and answers with both amounts at today's rate.

**Also:**

- **`SyncOrderStock`** gains removing a line, which puts back what it took.
- **The fee copy** moves from intake's action to the work order, so the fee endpoint can use it too.
- **The permission table** gains the line, fee and setting rows.
- **The API description** gains the 6 operations, and `make api-diff` must show no difference.
- **New validation helpers:** `present`, `date` and `required_if_accepted`, with Laravel's messages.

## Choices

1. **The Playwright specs:**
   - ★ `parts` passes now.
   - `intake` still waits for Phase 9's slip.
2. **The work-order settings page:**
   - ★ its diagnostic fee card works now, so only the intake slip's card shows an error until Phase 9.

## Tests

Ported:

- **`LinesTest`:**
  - a part priced with VAT and totalled from it;
  - labor priced without VAT;
  - the work order's totals;
  - a line keeping its rate;
  - no VAT outside the VAT system;
  - the rules by kind;
  - archived items refused;
  - a line only through its own work order;
  - a technician adding labor.
- **`StockTest`:**
  - reserved while open;
  - out of stock when done, linked to the work order;
  - kept out when picked up;
  - back when reopened or cancelled;
  - a quantity changed after the work is done;
  - a part added to a done work order, then removed;
  - parts moving with the work order;
  - stock below zero.
- **`OrderedPartsTest`:**
  - the marker and its date;
  - parts arriving oldest first;
  - goods received elsewhere ignored;
  - clearing the marker;
  - the dashboard's order.
- **`DiagnosticFeeTest`:**
  - the setting's rules and amounts;
  - no fee while it's off;
  - the copy at intake;
  - the amount kept;
  - charged, waived and automatic;
  - today's fee on an older work order.
- **`PermissionsTest`'s** line and fee rows.

New:

- the 422 bodies compared with the PHP validator's: the line and the fee setting.

## Done when

- **`make api-diff`** shows no difference for Phases 2 to 8.
- **The tests pass,** with `make lint` and `make test`.
- **Playwright:** `parts` passes, with the specs of the earlier phases.
- **The browser,** at 390 px too:
  - parts and labor on a work order's page, with the totals and the fee;
  - the fee's card in the settings;
  - stock leaving when the work is done;
  - the dashboard's waiting parts.
- **This record gets an As built,** and [011](011-roadmap.md) its notes.

## As built (2026-12-13)

Everything above, with both recommended choices.

**Where it is:**

- **The handlers:**
  - `src/http/handlers/work/lines.rs`: store, update and destroy;
  - `src/http/handlers/work/diagnostic_fees.rs`: the setting's show and update, and `choose` for a work order.

  The routes are in `src/routes/api/work.rs`. The line's route parameter is `{work_order_line}`, so the framework binds it, and the description names it `{line}`, as PHP's did.
- **The resource:** `DiagnosticFeeResource`.
- **The actions:**
  - `sync_line_stock`, with `removing`, which `sync_order_stock` now calls for each line;
  - `diagnostic_fee`, now public, which intake and the fee endpoint share.
- **The validation helpers:** `present`, `valid_date` and `required_if_accepted`.

**Checked:**

- **`make api-diff`: all 159 blocks match,** the 6 new operations included.
- **Tests:**
  - `tests/lines.rs` (17) ports `LinesTest` and `DiagnosticFeeTest`. It adds a labor line's description on an edit, a removed line, the 422 bodies, and the missing `applies`;
  - `tests/stock.rs` (14) ports `StockTest` and `OrderedPartsTest`. It adds an ordered part keeping its first date;
  - the permission table has its 44 rows.

  The 422 bodies are compared with the PHP validator's output, from the PHP repository, read-only, against `php_reference`. 206 Rust tests and the 40 Vitest specs pass, and clippy and rustfmt are clean.
- **Playwright:** `parts` passes, with `receipt`, `technician`, `phone`, `sign-in` and `language`: 12 tests.
  - `intake` now passes up to the slip, and fails only on its PDF, which is Phase 9's.
- **In Chrome at 390 px, then 1280 px, as the imported `admin`:**
  - the fee setting with both prices;
  - a new work order with the fee, charged automatically while it had no lines;
  - a part with what's available at the location, ordered with an expected date, and labor typed without VAT;
  - the fee no longer charged once there were lines, and the totals;
  - the dashboard listing a work order whose part arrived first, marked "Стигло";
  - stock leaving at "Поправљено", with the stock card naming the work order;
  - no sideways scroll. The only failed call is the intake slip's setting.

**Found while building:**

- **A labor line's description can't be a `Sometimes`.** PHP kept a description an edit left out, but also required it for labor, and a missing `Sometimes` skips `required`. It stays an `Option`, so the 422 bodies match. A part's description that an API client leaves out on an edit is cleared, where PHP kept it. The SPA always sends it. AGENTS.md now says so.
- **PHP's line rules put `item_id` right after `kind`,** so an unknown item is the message's first error. The rules are added in that order.

**Left for later:**

- `GET`/`PUT /api/settings/intake-slip` and the slip itself come in Phase 9. Until then the work-order settings page shows one error toast, and the `intake` spec stops at the slip.
