// Labels for locations, lots, serial units and products (ADR 0124). Data comes from data.json
// (see crates/inventory/src/labels.rs): the page and label size, and per label its texts and
// the widths of the bars and spaces of its Code 128 symbol, in modules.
#let d = json("data.json")

// Labels in the document language with English for missing ones (ADR 0101).
#let l = json("labels.json")

#let pg = d.page
#set document(title: l.title)
#set text(size: pg.text_pt * 1pt, lang: d.language)
#set par(leading: 0.35em)
#set page(
  width: pg.width_mm * 1mm,
  height: pg.height_mm * 1mm,
  margin: (x: pg.margin_x_mm * 1mm, y: pg.margin_y_mm * 1mm),
)

// A Code 128 symbol: bar, space, bar... each `module` millimetres wide per module.
#let symbol(pattern, module, height) = {
  let parts = ()
  let i = 0
  for c in pattern.clusters() {
    parts.push(box(width: int(c) * module * 1mm, height: height, fill: if calc.even(i) { black } else { none }))
    i += 1
  }
  box(stack(dir: ltr, ..parts))
}

#let label(x) = block(
  width: pg.label_width_mm * 1mm,
  height: pg.label_height_mm * 1mm,
  inset: pg.padding_mm * 1mm,
  clip: true,
  breakable: false,
)[
  #text(size: pg.title_pt * 1pt, weight: "bold", x.title)
  #if x.subtitle != "" [ \ #x.subtitle]
  #if x.lot != "" or x.expiry != "" or x.serial != "" [
    \
    #if x.lot != "" [#l.lot *#x.lot* #h(0.8em)]
    #if x.expiry != "" [#l.expiry *#x.expiry* #h(0.8em)]
    #if x.serial != "" [#l.serial *#x.serial*]
  ]
  #v(1fr)
  #align(center)[
    #symbol(x.bars, x.module_mm, pg.bar_height_mm * 1mm)
    #v(0.6mm, weak: true)
    #text(size: pg.text_pt * 0.9pt, x.human)
  ]
]

#if pg.columns == 1 and pg.rows == 1 {
  for (i, x) in d.labels.enumerate() {
    if i > 0 { pagebreak() }
    label(x)
  }
} else {
  grid(
    columns: (pg.label_width_mm * 1mm,) * pg.columns,
    rows: pg.label_height_mm * 1mm,
    ..d.labels.map(label),
  )
}
