// A4 documents for the business's clients (PHP log 021). Rust formats every text before it comes in, in the
// document's language; the templates only lay it out.

#let gray = rgb("#6b7280")
#let ink = rgb("#111827")
#let rule = rgb("#d1d5db")

// a text with its line breaks
#let lines(value) = value.split("\n").join(linebreak())

// a section's small heading; its gap is inside, as a stack leaves out its children's margins
#let label(title) = block(inset: (bottom: 3pt), text(size: 7pt, weight: "bold", tracking: 0.6pt, fill: gray, upper(title)))

#let rows(..items) = stack(..items.pos().filter(item => item != none))

#let layout(data, heading, body) = {
  set document(title: data.title)
  set page(paper: "a4", margin: (top: 14mm, x: 15mm, bottom: 16mm))
  // each line as tall as Dompdf made the PHP version's, measured in its PDF: 1.79 times the text's size, with the
  // baseline 1.27 of it from the top
  set text(font: "DejaVu Sans", size: 9pt, fill: rgb("#1f2937"), lang: data.lang, top-edge: 1.27em, bottom-edge: -0.52em)
  set par(leading: 0pt, spacing: 0pt)

  let business = data.business
  // CSS counts the border's width too
  block(width: 100%, stroke: (bottom: 1.2pt + ink), inset: (bottom: 8pt), below: 11.2pt, grid(
    columns: (58%, 1fr),
    rows(
      if business.name != none { text(size: 12pt, weight: "bold", fill: ink, business.name) },
      business.legal_name,
      business.address,
      business.contact,
      if business.numbers != none { text(fill: gray, business.numbers) },
    ),
    align(right, heading),
  ))

  body
}
