# 016: Phase 5, work orders, part 1: the plan

- **Status:** Accepted (2026-12-12, with the recommended choices: the user asked for the phase to be done in full); built on 2026-12-12 ([As built](#as-built-2026-12-12))
- **Date:** 2026-12-12
- **Related:** [011](011-roadmap.md#phase-5-work-orders-part-1), [014](014-phase-3-clients-and-api-conventions.md), [015](015-phase-4-tools-and-custom-fields.md), PHP log 009, 016, 019

Intake and the life of a work order: numbering, statuses and their history, the technician, the client's approval, and the dashboard. Lines and the diagnostic fee are changed in Phase 8, and the intake slip is printed in Phase 9.

Already done in Phase 1: the work-order models and the numbering setting, and `WorkStage`, `StatusColor` and `LineKind`.

## What gets built

**The endpoints,** with the PHP version's checks and order:

| Endpoint | Permission | Does |
|---|---|---|
| `GET /api/work-orders` | `work_orders.view` | a page of work orders: `search`, `open`, `status_id`, `client_id`, `asset_id`, `sort` (`created_at` or `number`, each with `-`), newest first |
| `POST /api/work-orders` | `work_orders.create` | intake; 201 |
| `GET /api/work-orders/{work_order}` | `work_orders.view` | with the accessories, the status history, the lines and the totals |
| `PUT /api/work-orders/{work_order}` | `work_orders.update` | the intake data, the accessories (replaced), the technician, the client's approval |
| `POST /api/work-orders/{work_order}/status` | `work_orders.update` | moves it to an active status and records the change; the same status again changes nothing |
| `GET /api/work-orders/assignees` | `work_orders.view` | active owners, managers and technicians, by name |
| `GET /api/work-orders/summary` | `work_orders.view` | the dashboard: open work orders per stage, the ten waiting for parts and the ten ready for pickup |
| `GET /api/work-order-statuses` | `work_orders.view` | every status in the business's order, archived ones included |

- **Intake (`CreateWorkOrder`),** in one transaction:
  - the next number;
  - the first active status of the `received` stage;
  - the first active location unless one is chosen;
  - the diagnostic fee copied from the setting while it's on;
  - the first status change;
  - the accessories in their order;
  - who took it in.

  `client_approved` records when and by whom.
- **The numbering (`NextWorkOrderNumber`):**
  - `{prefix}{next}`, or `{prefix}{year}-{next:4}` restarting each January;
  - numbers already taken are skipped;
  - the setting's row is locked until the work order is saved, so two intakes at once can't take the same number.
- **`WorkOrderRequest`:**
  - a client that isn't archived, and one of that client's tools;
  - an active location, or the one the order already has;
  - an assignee from the list, or the one already assigned;
  - the fault (at most 2,000 characters), visible damage, notes;
  - the warranty and approval flags;
  - up to 30 accessories.

  The field names come from `work.order`.
- **Search:** each word in the number or fault, the client, or the tool, whether archived or not.
- **`WorkOrderResource`** as the PHP version had it, with the client, the tool and the status. On a single work order it adds:
  - the accessories;
  - the status history;
  - the lines with their totals;
  - the diagnostic fee and the totals;
  - who created it and who recorded the approval.

  The dashboard's list adds the ordered parts.
- **`WorkOrderPolicy`,** and the permission table's work-order rows. The lines, the fee and the slip rows come with Phases 8 and 9.
- **The demo seeder's work orders,** which Phase 1 left out: 30 tools taken in at dates over the last two months, in random statuses, through the same intake and status change.
- **The API description** of the eight operations, with Scramble's names and its quirks. For example, a work order in a list is `WorkOrderResource & Record<string, never>`, while a single one is the plain reference.

## Choices

1. **Stock moves with the status from the start ★.**
   - Moving a work order to a "done" stage takes its parts out of stock, and reopening or cancelling puts them back (`SyncOrderStock`). A new location moves parts already taken.
   - Work orders from Phase 5 have no lines yet, but the imported ones do.
   - So `SyncOrderStock` comes forward from Phase 8. With it comes `RecordStockMovement` from Phase 7: the ledger row, and the balance updated in the same statement.
   - The alternative is to refuse status and location changes on work orders with parts until Phase 8.
2. **Money and the full resource now ★.**
   - `Money` (net and gross, rounded half up) comes forward from Phase 7, with its unit tests.
   - The lines, the fee and the totals then show as before.
   - The endpoints that change them stay in Phase 8.
3. **The `intake` Playwright spec opens the intake slip before it changes the status,** so it can pass only in Phase 9.
   - ★ Its steps run as a browser check now, without the slip, and the spec counts in Phase 9.

## Tests

Ported from the PHP version:

- **`WorkOrderTest`:**
  - intake with the received status, the main location and the history;
  - the required fields, and a tool that isn't the client's;
  - the approval;
  - the assignees;
  - an archived location;
  - the status change, its history, and an archived status;
  - the update replacing the accessories;
  - the open list and search.
- **`NumberingTest`:** the counter, the prefix, the yearly restart and continuation, and taken numbers skipped. The two tests of the numbering screen come with Phase 6.
- **`MoneyTest`.**
- **`ClientTest`'s** archived client who stays on their work order.
- **`PermissionsTest`'s** work-order rows.

New:

- the dashboard's counts and lists;
- the parts leaving and returning to stock with the status, and moving with the location;
- the 422 bodies compared with the PHP validator's.
- Two intakes at once are checked against the dev app, since a test runs in one transaction.

## Done when

- **`make api-diff`** shows no difference for Phases 2 to 5, or each is recorded.
- **The tests pass,** with `make lint` and `make test`.
- **In the browser, at 390 px too:**
  - the intake steps of the `intake` spec, with the client and tool drawers;
  - the status change;
  - the list, search and filters;
  - the edit form;
  - a tool's and a client's work orders;
  - the dashboard with real data;
  - in Latin too.
- **This record gets an As built,** and [011](011-roadmap.md) its notes.

## As built (2026-12-12)

Everything above, with the three recommended choices.

**Where it is:**

- **The handlers:** `src/http/handlers/work/`:
  - `work_orders` (index, store, show, update, and the `details` everything uses);
  - `status_changes`, `work_order_statuses`, `assignees`, `summary`.

  The routes are in `src/routes/api/work.rs`.
- **The resources:** `WorkOrderResource`, `WorkOrderStatusResource` and `AssigneeResource` in `src/http/resources/work/`.
- **The actions:**
  - `src/actions/work/`: `create_work_order`, `next_work_order_number` with `peek`, `change_work_order_status`, `sync_order_stock`;
  - `src/actions/inventory/`: `record_stock_movement` and `ensure_stock_level`.
- **The rest:**
  - `support::money`, with the PHP version's `MoneyTest`;
  - `User::assignable`;
  - `WorkOrderPolicy`;
  - the work order's search-text hook;
  - the demo's 30 work orders.

**Checked:**

- **`make api-diff`: 76 of 77 blocks match.** The difference is `POST /work-order-statuses` on the statuses path, which comes with the status settings in Phase 6.
- **Tests:**
  - `tests/work_orders.rs` (13) ports `WorkOrderTest`, `ClientTest`'s archived client, and the new tests;
  - `tests/numbering.rs` (5) ports `NumberingTest` without its two numbering-screen tests;
  - the permission table was meant to gain the 7 work-order rows. As in Phase 4, only its setup did, and Phase 6 added them ([017](017-phase-6-settings-and-users.md#as-built-2026-12-12));
  - the demo test checks the 30 work orders, numbered in the order they were received.

  The 422 bodies are compared with the PHP validator's output. 118 Rust tests and the 40 Vitest specs pass, and clippy and rustfmt are clean.
- **Two intakes at once:** five intakes sent to the dev app at the same moment got the numbers 61 to 65.
- **In Chrome at 390 px, as the imported `admin`:**
  - the `intake` spec's steps, without the slip: the client and the tool added in their drawers, the work order opened;
  - the status changed, recorded twice in the history;
  - the edit form saved;
  - the list and its search;
  - a tool's work orders on the tool's page;
  - the dashboard with the imported data, in Cyrillic and Latin;
  - no sideways scroll.

**Found while checking:**

- **A rule added at runtime for an item of a list is not nullable until it's marked.** An accessory's `serial_number: null`, which the form sends, got the framework's "must be a string".
  - The struct's own `Option` fields are nullable by their type, but a path like `accessories.0.serial_number` isn't.
  - It's now `.nullable(…)`, and the update test sends a `null`. `AGENTS.md` has the rule.
- **Fields a `PUT` leaves out keep their values** where PHP's `fill` kept them: the location, technician, visible damage, notes and warranty, through `Sometimes`.
  - `client_approved` and `accessories` left out mean "no", as PHP's `boolean()` and `validated()` read them.
  - A `null` location keeps the current one, where PHP would have failed on the database's `not null`.
- **utoipa wraps an inlined object that has a doc comment in an `allOf`.** `totals`' comment is a plain one so the types match.
- **A work order in a list is `WorkOrderResource & Record<string, never>` in the types, and a single one is the plain reference.** `WithRelations<T>` marks the list items, which a tool didn't need since Scramble typed it the same way everywhere.

**Left for later:**

- `GET /api/locations`, which the work-order form loads for its location select, answers 404 until Phase 6. The form still saves, keeping the location.
- The `intake` Playwright spec, with its slip step: Phase 9.
- The lines and diagnostic fee endpoints, and `MarkArrivedParts`: Phase 8.
