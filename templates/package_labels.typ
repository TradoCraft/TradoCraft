// Labels for the packages of a delivery note (ADR 0144), one per page. Data comes from data.json
// (see crates/delivery/src/packing_docs.rs): the label size, the addresses, and per package the
// widths of the bars and spaces of its symbol, in modules.
#let d = json("data.json")

// Labels in the document language with English for missing ones (ADR 0101).
#let l = json("labels.json")

#let pg = d.page
#let tall = pg.height_mm > pg.width_mm
#let small = pg.text_pt * 1pt
#let big = pg.title_pt * 1pt

#set document(title: l.title + " " + d.number)
#set text(size: small, lang: d.language)
#set par(leading: 0.4em)
#set page(width: pg.width_mm * 1mm, height: pg.height_mm * 1mm, margin: pg.padding_mm * 1mm)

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

#let from = [
  #text(fill: luma(60), l.from) #d.company.name#if tall [ \ #d.company.street \ #d.company.city_line #d.company.country_code]
]
// `scale` makes the address smaller, for one that is too long for the label.
#let to(scale) = [
  #if tall [#text(fill: luma(60), l.ship_to) \ ]
  #text(size: big * scale, weight: "bold", d.ship_to.name) \
  #set text(size: if tall { big * scale } else { calc.max(small * scale, 5pt) })
  #d.ship_to.street \
  #d.ship_to.city_line #d.ship_to.country_code
]
#let details(x) = [
  // The number of the package too, when packages were removed: "2 / 2" can be package 3.
  #if tall or x.number != x.index [#text(fill: luma(60))[#l.package#if x.number != x.index [ #x.number]] \ ]
  #text(size: big, weight: "bold")[#x.index / #d.count] \
  #d.number
  #if x.weight != "" [ \ #x.weight]
  #if d.carrier != "" [ \ #d.carrier]
  #if tall and d.tracking_number != "" [ \ #l.tracking #d.tracking_number]
]
#let code(x) = align(center)[
  #symbol(x.bars, x.module_mm, pg.bar_height_mm * 1mm)
  #v(0.8mm, weak: true)
  #x.human
]

#let parts(x, scale, gap) = if tall {
  from
  line(length: 100%, stroke: 0.5pt)
  v(3mm)
  to(scale)
  gap
  line(length: 100%, stroke: 0.5pt)
  details(x)
  gap
  code(x)
} else {
  grid(columns: (1fr, auto), gutter: 3mm, [#from \ #to(scale)], align(right, details(x)))
  gap
  code(x)
}

// One page per label: the largest address that leaves room for the rest.
#let label(x) = layout(area => {
  let fits(scale) = measure(width: area.width, parts(x, scale, v(2mm))).height <= area.height
  let scale = (1, 0.8, 0.65, 0.5, 0.4).find(fits)
  block(height: area.height, width: 100%, parts(x, if scale == none { 0.4 } else { scale }, v(1fr)))
})

#for (i, x) in d.labels.enumerate() {
  if i > 0 { pagebreak() }
  label(x)
}
