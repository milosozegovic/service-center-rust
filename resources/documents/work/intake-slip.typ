// What the client gets when they leave a tool (PHP log 021).
#import "/layout.typ": layout, lines, label, rows, gray, ink, rule

#let data = json(bytes(sys.inputs.data))

#let heading = rows(
  text(size: 8pt, weight: "bold", tracking: 1pt, fill: gray, upper(data.heading.title)),
  1pt,
  text(size: 15pt, weight: "bold", fill: ink, data.heading.number),
  2pt,
  data.heading.received,
)

#let section(body) = block(width: 100%, below: 10pt, body)
// the padding inside the border, as CSS counts it
#let framed(value) = block(width: 100%, inset: (x: 7.75pt, y: 5.75pt), stroke: 0.75pt + rule, lines(value))

#show: body => layout(data, heading, body)

#if data.location != none {
  section[#text(fill: gray)[#data.location.label:] #data.location.text]
}

#section(grid(
  columns: (50%, 50%),
  pad(right: 12pt, rows(label(data.client.title), text(weight: "bold", fill: ink, data.client.name), ..data.client.lines)),
  rows(label(data.tool.title), text(weight: "bold", fill: ink, data.tool.name), ..data.tool.lines),
))

#section[
  #label(data.fault.title)
  #framed(data.fault.text)
]

#if data.visible_damage != none {
  section[
    #label(data.visible_damage.title)
    #framed(data.visible_damage.text)
  ]
}

#section[
  #label(data.accessories.title)
  #if data.accessories.items.len() == 0 {
    data.accessories.none
  } else {
    rows(..data.accessories.items.map(item => [
      – #item.description
      #if item.serial != none { text(fill: gray)[(#item.serial)] }
    ]))
  }
]

#if data.under_warranty != none {
  section(text(weight: "bold", fill: ink, data.under_warranty))
}

#if data.diagnostic_fee != none {
  section(data.diagnostic_fee)
}

#if data.terms != none {
  section(text(size: 8pt, fill: gray, lines(data.terms)))
}

// 34pt from the last section, whose 10pt CSS let the signatures' margin take in
#v(24pt)
#block(breakable: false, grid(
  columns: (1fr, 1fr),
  column-gutter: 48pt,
  block(width: 100%, stroke: (top: 0.75pt + ink), inset: (top: 3pt), data.signatures.client),
  block(width: 100%, stroke: (top: 0.75pt + ink), inset: (top: 3pt), data.signatures.shop),
))
