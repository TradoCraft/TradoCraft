// Customer statement template. Data comes from data.json (see crates/finance/src/statements.rs):
// what a customer owes on a day, one table per currency.
#let d = json("data.json")
// Labels in the document language with English for missing ones (ADR 0101): written by the
// renderer from the translation catalogue (crates/core/i18n/documents, company overrides).
#let l = json("labels.json")
#set document(title: l.title + " " + d.day)
#set text(size: 9.5pt, lang: d.language)
#set page(
  paper: "a4",
  margin: 18mm,
  footer: context align(right, text(7.5pt, fill: luma(110))[
    #l.page #counter(page).display() / #counter(page).final().first()
  ]),
)
#let party(label, p) = [
  #text(fill: luma(80), label) \
  #strong(p.name) \
  #p.street \
  #p.postal_code #p.city \
  #p.country_code
  #if p.vat_number != none and p.vat_number != "" [ \ #l.vat #p.vat_number ]
]

#grid(columns: (1fr, 1fr), gutter: 12mm, party(l.seller, d.seller), party(l.customer, d.customer))

#v(9mm)
= #l.title
#l.day #d.day

#for c in d.currencies [
  #v(4mm)
  #table(
    columns: (auto, 1fr, auto, auto, auto, auto, auto),
    align: (left, left, left, left, right, right, right),
    stroke: (x: none, top: none, bottom: 0.35pt + luma(210)),
    table.header(..(l.date, l.document, l.reference, l.due, l.late, l.amount, l.open).map(t =>
      table.cell(fill: luma(240), strong(t)))),
    ..c.items.map(i => (
      i.date,
      [#l.at("kinds." + i.kind, default: i.kind) #i.document],
      if i.payment_reference != none { i.payment_reference },
      if i.due_date != none { i.due_date },
      if i.days_overdue > 0 { strong(str(i.days_overdue)) },
      i.amount,
      i.open,
    )).flatten(),
  )
  #align(right, table(
    columns: (auto, auto), align: (left, right), stroke: none, inset: (x: 2mm, y: 1mm),
    strong(l.total), strong([#c.total #c.currency]),
    ..if c.overdue != none { (l.overdue, [#c.overdue #c.currency]) },
  ))
]
#if d.payment_iban != none [
  #v(3mm)
  #block(breakable: false, stroke: 0.5pt + luma(160), inset: 3mm)[#l.pay_to #strong(d.payment_iban)]
]
#v(3mm)
#text(fill: luma(80), l.note)
