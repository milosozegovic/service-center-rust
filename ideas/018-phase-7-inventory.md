# 018: Phase 7, inventory, part 1: the plan

- **Status:** Accepted (2026-12-12, with the recommended choices: the user asked for the phase to be done in full); built on 2026-12-12 ([As built](#as-built-2026-12-12))
- **Date:** 2026-12-12
- **Related:** [011](011-roadmap.md#phase-7-inventory-part-1), [016](016-phase-5-work-orders.md), [017](017-phase-6-settings-and-users.md), PHP log 010, 018, 019

The parts catalog and its stock: items, units and categories, receipts, corrections and suppliers. The ledger (`RecordStockMovement`), `Money` and `RepriceItems` came earlier, in Phases 5 and 6. The parts on work orders come in Phase 8.

## What gets built

| Endpoint | Permission | Does |
|---|---|---|
| `GET /api/units`, `GET /api/item-categories` | `inventory.view` | the units in their order; the categories by name in the request's alphabet |
| `GET /api/items` | `inventory.view` | the items with their stock and what open work orders reserve; search, filters, the duplicate check and sorting |
| `POST /api/items`, `PUT /api/items/{item}` | `inventory.update` | add or edit an item; a new unit or category name is added to its list; the price's other amount at the business's rate |
| `GET /api/items/{item}` | `inventory.view` | with stock, reserved and available per location, the work orders that reserve it, and the last purchase |
| `DELETE /api/items/{item}` | `inventory.update` | archive; refused while it has stock or is reserved on an open work order |
| `GET /api/items/{item}/movements` | `inventory.view` | the stock card, newest first |
| `POST /api/items/{item}/adjustments` | `inventory.adjust` | a count, damage, loss or another change; a count that changes nothing is refused |
| `GET /api/receipts`, `GET /api/receipts/{receipt}` | `inventory.view` | newest first with line counts and totals; one with its lines |
| `POST /api/receipts` | `inventory.update` | goods into stock at a location, line by line, in one transaction |
| `GET`, `POST /api/suppliers`, `PUT /api/suppliers/{supplier}` | view / `inventory.update` | by name, archived ones included; add, edit, archive or restore |

**The rules the PHP version kept:**

- **Names compared as search compares them:** a unit or category typed as "KOM" picks "ком", and a supplier's name is unique that way (`AddedByName`, `UniqueName`).
- **The part number is required;** the code (`sku`) is optional and unique whatever its case, among items that aren't archived.
- **Search** covers the name, manufacturer, category, compatible models, part number, code and barcode. Codes are also stored without spaces, so `1.2.3.4567`, `1234567` and `1 2 3 4567` find the same part. The duplicate check compares `part_number_key`.
- **The ledger:** each movement adds to the balance in one `insert … on conflict … returning`. A count locks the balance row first, so its difference is from the stock it saw. Negative stock is allowed.
- **Amounts** have 2 decimals and quantities 3, sent as strings. A receipt's total rounds each line to the fening, then adds the lines up, in SQL for the list and in Rust for the lines, with the same half-up rounding.
- **A new receipt or correction answers 201,** and so does a new item or supplier.

**Also:**

- **The resources:** `ItemResource`, `UnitResource`, `CategoryResource`, `SupplierResource`, `ReceiptResource`, `StockMovementResource`.
- **The actions:** `ReceiveStock`, `AdjustStock`, the ledger's `lockedBalance`, and the item's search text and part number key, kept by the model's hooks.
- **New validation helpers:** numeric `gt`, `not_in:0`, `required_if`, and `min`/`max` with decimal bounds such as `99999999.99`.
- **The permission table** gains the 11 inventory rows, and "anyone signed in reads the units".
- **The API description** gains the 16 operations, and `make api-diff` must show no difference.
- **The demo** gets the PHP version's 20 power tool parts, three suppliers and four receipts, while there are no items.

## Choices

1. **`MarkArrivedParts` comes forward ★.** `ReceiveStock` marks ordered parts on open work orders as arrived, oldest first, as far as the received quantity covers them. It's Phase 8's, but it's one query and a loop, and with it the receipt is done once. The alternative is to leave it out and change `ReceiveStock` in Phase 8.
2. **What open work orders reserve comes now ★,** read from `work.order_lines`, where only Phase 8 writes: the list's `reserved`, the item's `stock_levels[].reserved` and `available`, `reserved_by`, and refusing to archive a reserved item. The API types have them, and the work orders' stock (Phase 5) already fills the lines' consumed quantities. The alternative leaves them out until Phase 8, with the types differing until then.
3. **The Playwright specs:**
   - ★ `receipt`, `technician` and `phone` pass now; `phone`'s five pages all list real rows with the items list.
   - `parts` and `intake` stay with Phases 8 and 9.

## Tests

Ported:

- **`ItemTest`:**
  - both amounts of a price;
  - a name, unit and part number needed, but not a code;
  - a unit found in either script and a new category added;
  - codes unique in any case, with an archived item's code free again;
  - the duplicate part number however it was typed;
  - search by name, part number, code and barcode, with or without spaces;
  - sorting by manufacturer, then name, and by part number;
  - archiving refused with stock, then allowed after a count to zero;
  - archiving refused while reserved on an open work order, and allowed once the work is done and the stock is zero. The work-order line is written directly, since its endpoint comes in Phase 8.
- **`ReceiptTest`:** receiving with totals and the last purchase, the stock card's balances, stock per location, and the line rules.
- **`AdjustmentTest`:** a count, damage and loss, another change with its note, no change refused, and stock below zero.
- **`PermissionsTest`'s** inventory rows, and anyone reading the units.

New:

- the 422 bodies compared with the PHP validator's: the item, the receipt with its lines, the correction and the supplier;
- the lists' strict query checks;
- the receipts' search by supplier or document number;
- suppliers: a name taken in either script, archiving, and an archived one refused on a receipt;
- ordered parts marked arrived by a receipt.

## Done when

- **`make api-diff`** shows no difference for Phases 2 to 7.
- **The tests pass,** with `make lint` and `make test`.
- **Playwright:** `receipt`, `technician` and `phone` pass, with `sign-in` and `language`.
- **The inventory screens work in the browser,** at 390 px too: the item list with its filters, an item with a correction, a receipt with a new item and a new supplier, the receipts and the suppliers.
- **`make demo`** adds the parts and receipts on a database without items.
- **This record gets an As built,** and [011](011-roadmap.md) its notes.

## As built (2026-12-12)

Everything above, with the three recommended choices.

**Where it is:**

- **The handlers:** `src/http/handlers/inventory/`: `items`, `item_movements`, `stock_adjustments`, `receipts`, `suppliers`, and `units` with the categories. The routes are in `src/routes/api/inventory.rs`.
- **The resources:** `src/http/resources/inventory/`.
- **The actions:**
  - `actions::inventory`: `receive_stock`, `adjust_stock` and `locked_balance`; the ledger's `Movement` gained the receipt, the purchase price, the reason and the note;
  - `actions::work::mark_arrived_parts`.
- **The models:**
  - `Item` keeps its search text and part number key in its hooks, and `Price::typed` gives both amounts;
  - `Unit::find_or_add` and `Category::find_or_add`;
  - `WorkOrderLine::reserving` and `on_open_order`.
- **The policies:** `ItemPolicy`, `ReceiptPolicy`, `SupplierPolicy`.
- **The validation helpers:**
  - `greater_than` and `not_zero`;
  - `at_least` and `at_most` take the bound as written, such as `99999999.99`;
  - `support::decimal::of` reads a request's number.
- **The demo:** `database/seeders/inventory_demo.rs`, which `make demo` runs while there are no items, archived ones included.

**Checked:**

- **`make api-diff`: all 146 blocks match,** the 16 new operations and their schemas included.
- **Tests:**
  - `tests/items.rs` (17) ports `ItemTest`. It adds the edit, the stock at one location, the list's query check, the item with what's reserved and the last purchase, the categories, and the 422 bodies;
  - `tests/receipts.rs` (11) ports `ReceiptTest`. It adds the list, its search and totals, the arrived parts, the suppliers, and the 422 bodies;
  - `tests/adjustments.rs` (7) ports `AdjustmentTest`. It adds a count at an archived location and the 422 bodies for each reason;
  - the permission table has its 38 rows, and every role reads the units;
  - the demo test checks the 20 parts, three suppliers and four receipts, once.

  The 422 bodies are compared with the PHP validator's output, from the PHP repository, read-only, against `php_reference`. 175 Rust tests and the 40 Vitest specs pass, and clippy and rustfmt are clean.
- **Playwright:** `receipt`, `technician` and the five `phone` pages pass, with `sign-in` and `language`: 11 tests.
- **In Chrome at 390 px, then 1280 px, as the imported `admin`:**
  - the item list's search, "only in stock", and the view kept in the URL;
  - a new item with a new category, the duplicate part number warning, and both prices;
  - a receipt from the item's page with a new supplier from its dialog, then the receipt with its total;
  - a count on the item's page, and its stock card;
  - a receipt with an item added in the drawer;
  - the receipts' search, and the suppliers;
  - the list sorted by stock at desktop width, with an item reserved on the imported work orders;
  - no sideways scroll, no failed calls and no console errors.

**Found while building:**

- **PHP's `fill` kept what an edit left out.** An item's manufacturer, code, barcode, models and notes, and a supplier's phone, email and notes, are `Sometimes`, as AGENTS.md says. The item's category and price are cleared when left out, as PHP set them either way.
  - **Phase 6's locations had the same gap:** an edit without the address or phone cleared them. Fixed here, with a test in `tests/settings.rs`.
- **The query builder has no `nulls last`.** Sorting by manufacturer orders by `manufacturer is null` first, which puts the items without one last either way.
- **PHP listed a receipt's line errors field by field,** every line's item first, then every quantity, as it expanded `lines.*.item_id`. The rules are added in that order.

**Left for later:**

- The work-order lines' endpoints, which write the lines that reserve and order parts, come in Phase 8 ([011](011-roadmap.md#phase-8-parts-and-labor-on-work-orders)). This phase reads those lines, and the tests write them directly.
