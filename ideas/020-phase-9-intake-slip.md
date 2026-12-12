# 020: Phase 9, the intake slip: the plan

- **Status:** Accepted (2026-12-13, with the recommended choices: the user asked for the phase to be done in full); built on 2026-12-13 ([As built](#as-built-2026-12-13))
- **Date:** 2026-12-13
- **Related:** [008](008-documents-pdf.md), [011](011-roadmap.md#phase-9-the-intake-slip), [016](016-phase-5-work-orders.md), PHP log 021

The PDF the shop prints at intake and gives the client, and the groundwork for later documents. [008](008-documents-pdf.md) chose Typst, and Phase 0's spike rendered Cyrillic with it.

## What gets built

| Route | Permission | Does |
|---|---|---|
| `GET /documents/work-orders/{work_order}/intake-slip` | `work_orders.view` | the slip as a PDF, `inline`, named `prijemni-list-{number}.pdf`; a session route, so someone signed out is sent to `/login` |
| `GET`, `PUT /api/settings/intake-slip` | `settings.manage` | the terms printed above the signatures, trimmed, up to 2000 characters |

**The slip, as the PHP version's:**

- **Header:** the business's name, its legal name if different, address, phone and email, the JIB, and the PDV number for a VAT payer.
- **Title:** "Пријемни лист", the number, and when it was taken in, in the business's time zone.
- **The location,** only when the business has more than one.
- **Client:** name, phone, email, address, JIB and PDV number.
- **Tool:** brand and model, the type, the serial number, and the custom fields that have a value.
- **Intake:** the fault and the visible damage with their line breaks, the accessories with their serial numbers or "Без прибора.", and "Поправка у гаранцији.".
- **The diagnostic fee** the client pays if the tool isn't repaired, with VAT for a VAT payer, unless the shop waived it.
- **The terms,** then the two signatures, the shop's with who took the tool in.
- **Not on it:** the internal notes, the technician, the status, and other prices.

**The rules:**

- **In the business's language** (`APP_LOCALE`), whoever prints it.
- **The business's own labels** (tool types, fields, choices) are in Latin for `sr-Latn`; what was typed stays as typed.
- **Dates and amounts:**
  - `14.10.2026. 09:35` and `1.234,50 KM` in Serbian;
  - `14/10/2026 09:35` and `1,234.50 KM` in English;
  - number fields without grouping (`2200`).

**How, from [008](008-documents-pdf.md):**

- **`src/documents/`:** the renderer, which is Typst's world with only the embedded templates, fonts and data, and the formatting helpers. `work/intake_slip.rs` gathers the slip's data.
- **`resources/documents/`:** `layout.typ`, `work/intake-slip.typ`, and the fonts, all compiled into the binary.
- **The data goes in as JSON,** already formatted, so a template only lays it out, and nothing a user typed becomes Typst source.
- **`BUSINESS_TIMEZONE`,** `Europe/Sarajevo` by default, as in the PHP version.

## Choices

1. **What the tests check:**
   - ★ The slip's data, the way the PHP tests checked its HTML, plus one test that renders a full slip and reads the PDF's text back, with a PDF reader as a dev dependency.
   - The other way would be to check only that the answer is a PDF.
2. **The fonts:**
   - ★ DejaVu Sans, regular and bold: the same files the PHP version's Dompdf used, committed with their license under `resources/documents/fonts/` and embedded.
   - The other way would be the server's fonts, which a static binary can't count on.
3. **The Playwright spec:** ★ `intake` passes in full, with its PDF step.

## Tests

Ported, from `IntakeSlipTest`:

- the PDF, for anyone who can see work orders;
- someone signed out sent to sign in;
- a 404 for a work order that doesn't exist;
- what's on the slip, and what isn't;
- no accessories, warranty or damage;
- the business's time zone, in summer and winter;
- the business's language, whoever prints it;
- Latin labels;
- English;
- the location only with more than one;
- the diagnostic fee, with VAT, and waived;
- the terms, with their line breaks and as text;
- the header;
- the terms setting: empty at first, trimmed, cleared, and its 2000-character limit.

Also:

- the permission table's three rows;
- the PDF's text read back.

## Done when

- **`make api-diff`** shows no difference: every operation is in Rust.
- **The tests pass,** with `make lint` and `make test`.
- **Playwright:** all 13 tests pass, `intake` included.
- **The PDF, by eye,** next to the PHP version's for the same work order, and in the browser at 390 px: the button, the settings card.
- **This record gets an As built,** and [011](011-roadmap.md) and [008](008-documents-pdf.md) their notes.

## As built (2026-12-13)

Everything above, with the three recommended choices.

**Where it is:**

- **`src/documents/`:**
  - `mod.rs`: the Typst engine, which serves only the embedded templates and fonts; `render`; `inline`, the PDF's response; and `Format`, the texts, dates, numbers and amounts in the document's language, with the business's header;
  - `work/intake_slip.rs`: `IntakeSlip`, which gathers the slip's data in the business's language, or in one a test chooses with `in_language`.
- **`resources/documents/`:** `layout.typ`, `work/intake-slip.typ`, and `fonts/` with DejaVu Sans, regular and bold, and their license.
- **The routes:**
  - the slip in `src/routes/web.rs`, behind the framework's `Authenticate`, which sends a signed-out browser to `/login`;
  - the terms setting in `src/routes/api/work.rs`.
- **The handlers:** `src/http/handlers/work/intake_slips.rs`, with `IntakeSlipSettingsResource`.
- **The setting:** `BUSINESS_TIMEZONE` in `config::business`, `Europe/Sarajevo` by default. The framework's time library has the time zones built in, so a static binary needs no system copy.
- **The crates:** `typst` 0.15.1, `typst-layout` 0.15.1, `typst-pdf` 0.15.1 and `typst-as-lib` 0.18.0, pinned exactly, with `pdf-extract` 0.12 for the tests.

**Checked:**

- **`make api-diff`: all 164 blocks match.** Every operation the SPA calls is in Rust. Five operations of the PHP version's are still missing: Fortify's, which no screen calls ([Found while building](#found-while-building)).
- **Tests:**
  - `tests/intake_slip.rs` (16) ports `IntakeSlipTest`. The PHP tests searched the slip's HTML, and these search its data, the JSON the template gets. One also renders a full slip and reads its text back from the PDF: the Cyrillic, the line breaks, and terms with `<b>` and `#set page(..)` printed as text;
  - a unit test for the number and amount formats;
  - the permission table has its 47 rows, the slip's included.

  223 Rust tests and the 40 Vitest specs pass, and clippy and rustfmt are clean.
- **Playwright:** all 13 tests pass. `intake` prints the slip and gets a PDF.
- **The PDF by eye,** next to the PHP version's for the same work order, both rendered from this app's dev database. The PHP one was rendered read-only, with its caches in a scratch folder.
  - The same content and order: a company client with a JIB, the tool's fields, three accessories, warranty, the fee with VAT, and terms over two lines.
  - Every line within half a point of the PHP one's.
- **In Chrome at 390 px:** the slip's button by the title, the terms saved in the settings card, the PDF opened without a `Referer`, and a signed-out browser sent to `/login`. No sideways scroll and no failed calls.
- **Size and speed:** the PDF is about 39 KB. A clean build takes about 40 seconds longer, as the spike measured.

**Found while building:**

- **Dompdf's lines are taller than the CSS asked for:** 1.79 times the text size, with the baseline 1.27 of it from the top. The layout sets the same line box, measured from the PHP version's PDF, instead of the 1.4 its CSS named.
- **The PHP version's CSS collapsed margins:** the last section's 10pt is inside the signatures' 34pt. A Typst stack also leaves out its children's margins, so the gap under a section's heading is inside it.
- **Scramble called the terms setting's body optional,** as all its fields are. The description's modifier marks it so.
- **Five of Fortify's operations aren't ported:** the forgotten and reset password, the profile information, and the password confirmation and its status. Fortify registered them, but no screen calls them, and the first two need email. [questions.md](questions.md) has the question, with leaving them for the email provider as the recommendation.

**Left for later:**

- Phase 10: going live.
- The PHP log's later ideas for documents stay later: two copies on a sheet, the business's logo, and a QR code.
