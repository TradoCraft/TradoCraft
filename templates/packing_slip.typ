// Packing slips of a delivery note (ADR 0144), one package per page. Data comes from data.json
// (see crates/delivery/src/packing_docs.rs).
#let d = json("data.json")

// Labels in the document language with English for missing ones (ADR 0101).
#let l = json("labels.json")

#let types = (
  "box": l.type_box,
  "pallet": l.type_pallet,
  "crate": l.type_crate,
  "envelope": l.type_envelope,
  "other": l.type_other,
)

#set document(title: l.title + " " + d.number)
#set text(size: 9.5pt, lang: d.language)
#set page(
  paper: "a4",
  margin: (x: 18mm, top: 18mm, bottom: 22mm),
  footer: context [
    #set text(7.5pt, fill: luma(110))
    #d.company.name · #d.company.street · #d.company.city_line
    #h(1fr) #l.page #counter(page).display() / #counter(page).final().first()
  ],
)

#let slip(p) = [
  #grid(
    columns: (1fr, 1fr),
    [
      #text(15pt, weight: "bold", d.company.name) \
      #d.company.street \
      #d.company.city_line \
      #d.company.contact
    ],
    align(right)[
      #v(14mm)
      #align(left, box(width: 70mm)[
        #text(fill: luma(100), size: 8pt, l.ship_to) \
        *#d.ship_to.name* \
        #d.ship_to.street \
        #d.ship_to.city_line \
        #if d.ship_to.country_code != d.company.country_code [#d.ship_to.country_code]
      ])
    ],
  )

  #v(10mm)
  #text(18pt, weight: "bold", l.title)
  #h(1fr)
  #text(18pt, weight: "bold")[#l.package #if p.number == p.index [#p.index / #d.count] else [#p.number (#p.index / #d.count)]]
  #v(2mm)
  #table(
    columns: 5,
    stroke: none,
    inset: (x: 0pt, right: 10mm, y: 2pt),
    [#text(fill: luma(100), l.number)], [#text(fill: luma(100), l.order)],
    [#text(fill: luma(100), l.date)], [#text(fill: luma(100), l.carrier)],
    [#text(fill: luma(100), l.tracking)],
    [*#d.number*], [*#d.order_number*], [*#d.date*], [*#d.carrier*], [*#d.tracking_number*],
  )
  #v(1mm)
  #types.at(p.package_type, default: p.package_type)
  #if p.weight != "" [ · #l.weight *#p.weight*]
  #if p.size != "" [ · #l.size *#p.size*]
  #if p.sscc != "" [ · SSCC *#p.sscc*]

  #v(6mm)
  #table(
    columns: (auto, 1fr, auto, auto),
    align: (left, left, right, left),
    stroke: (x, y) => if y == 0 { (bottom: 0.7pt) } else { (bottom: 0.3pt + luma(210)) },
    inset: (x: 4pt, y: 5pt),
    table.header([*#l.code*], [*#l.description*], [*#l.qty*], [*#l.serial*]),
    ..p.lines.map(x => (x.code, x.description, [#x.quantity #x.unit], x.tracking)).flatten()
  )
]

#for (i, p) in d.packages.enumerate() {
  if i > 0 { pagebreak() }
  slip(p)
}
