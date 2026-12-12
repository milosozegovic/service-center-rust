# 008: PDFs without Dompdf

- **Status:** Accepted. Spike S8 confirmed Typst ([As built](#as-built-2026-12-08)), and Phase 9 built the intake slip with it ([020](020-phase-9-intake-slip.md#as-built-2026-12-13)).
- **Date:** 2026-12-07
- **Related:** [007](007-languages.md), PHP log 021

The PHP version renders the intake slip from a Blade view with Dompdf, and invoices will follow the same path. Laravel Rust has no PDF support, and no mature HTML-to-PDF renderer is written in Rust. Its MiniJinja views can render HTML to a string, but nothing turns that HTML into a PDF.

## Options

| Option | How | For | Against |
|---|---|---|---|
| **Typst, embedded** ★ | the `typst` compiler and `typst-pdf` as libraries; a `.typ` template per document; the data passed in as JSON | pure Rust, inside the binary, no service or browser on the server; precise typesetting, tables, any Unicode script with embedded fonts; renders in milliseconds; Apache-2.0 | a new template language (simple, close to Markdown plus functions); its Rust API isn't stable yet, so versions are pinned; adds a few MB to the binary |
| Headless Chrome | Chrome on the server, or a Gotenberg container, rendering MiniJinja HTML | all of CSS, templates in HTML | Chrome or a second service on every server, which the PHP version rejected for the same reason |
| `printpdf` / `genpdf` | drawing the page from Rust code | no template language | every line and table cell placed by hand; slow to build and to change |

**Recommendation:** Typst.

## How it works

- **`src/documents/`** replaces `app/Documents/`:
  - `mod.rs` holds the renderer: the Typst "world" (templates, fonts, the data file), plus the formatting helpers in the business's language;
  - `work/intake_slip.rs` builds the slip's data;
  - invoices go in `billing/` later.
- **Templates in `resources/documents/`:**
  - `layout.typ`: the page, the fonts, the business header;
  - `work/intake-slip.typ`.

  They're compiled into the binary (`include_str!`), like the migrations, so a release can't lose one.
- **Data goes in as JSON,** read by the template with `json(...)`. Values a user typed are never put into the template's source, so a client named `#set page(...)` is just text.
- **Formatting happens in Rust, before the data goes in:** `14.10.2026. 09:35` in the business's time zone, `1.234,56 KM`, labels in the business's language, configured labels in Latin for `sr-Latn` ([007](007-languages.md)). Templates only lay things out.
- **Fonts:** DejaVu Sans, as in the PHP version (Cyrillic and Serbian Latin), embedded with `include_bytes!`. The PDF carries only the letters it uses.
- **Nothing remote:** the Typst world only serves the embedded templates, fonts and data; it has no file system or network access.

## The intake slip

The same content and rules as the PHP version (PHP log 021): header, title, client, tool, intake, the diagnostic fee line, the terms, signatures; nothing internal. The same session route, `/documents/work-orders/{id}/intake-slip`, opened in a new tab, `inline` with the file name `prijemni-list-{number}.pdf`.

## Tests

- **The data:** a unit test checks what the slip is given, the way the PHP tests checked the HTML:
  - the language;
  - Latin labels;
  - the location;
  - the fee and the terms;
  - what's left out.
- **The PDF:** a test renders a full slip, checks that it's a PDF, and extracts its text to find the number, the client and a Cyrillic line.
- **By eye,** once: the Rust PDF next to the PHP one for the same work order.

## As built (2026-12-08)

Spike S8 ([011](011-roadmap.md#phase-0-as-built-2026-12-08)):

- **The crates:** `typst-as-lib` 0.18.0, which provides Typst's `World` for a template held in memory, with Typst 0.15.1 and `typst-pdf` 0.15.1.
- **The result:** an A4 page with Cyrillic and Latin text, a two-column grid, a table with right-aligned amounts and bold headings. The data was passed as a JSON string in `sys.inputs` and read with `json(bytes(..))`.
- **Speed and size:** it rendered in about 40 ms, and the PDF is 30 KB with selectable text.
- **The fonts:** DejaVu Sans regular and bold. The spike read Debian's copies, and Phase 9 embeds them from `resources/documents/fonts/`.
- **The cost:** Typst adds about 40 seconds to a clean build. It's added when Phase 9 starts, not before.
- **Phase 9** built it as above, with `resources/documents/` for the templates and fonts ([020](020-phase-9-intake-slip.md#as-built-2026-12-13)). The tests check the slip's data and read the PDF's text back, and the PDF was compared by eye with the PHP version's.
