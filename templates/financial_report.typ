// Financial reports (ADR 0141): trial balance, profit and loss, balance sheet, VAT, general ledger
// and journals. Data comes from data.json (see crates/accounting/src/report_export.rs): one table
// whose cells are already formatted.
#let d = json("data.json")

// Labels in the document language with English for missing ones (ADR 0101): written by the
// renderer from the translation catalogue (crates/core/i18n/documents, company overrides).
#let l = json("labels.json")

#set document(title: d.title)
#set text(size: if d.columns.len() > 9 { 6.5pt } else { 8.5pt }, lang: d.language)
#set page(
  paper: "a4",
  flipped: d.columns.len() > 6,
  margin: (x: 14mm, top: 15mm, bottom: 17mm),
  footer: context [
    #set text(7.5pt, fill: luma(110))
    #d.company · #l.generated #d.generated · #l.amounts_in #d.currency
    #h(1fr) #l.page #counter(page).display() / #counter(page).final().first()
  ],
)

#text(9pt, fill: luma(100), d.company) \
#text(16pt, weight: "bold", d.title) \
#text(10pt, d.subtitle.join(" · "))
#v(3mm)

#if d.rows.len() == 0 [
  #text(fill: luma(100), l.empty)
] else [
  #let bold(r) = r.style != "plain"
  #table(
    // The indented column holds the longest text and takes the space that is left.
    columns: range(d.columns.len()).map(i => if i == d.indent { 1fr } else { auto }),
    align: d.columns.map(c => if c.align == "right" { right } else { left }),
    inset: (x: 3.5pt, y: 2.6pt),
    stroke: none,
    fill: (_, y) => if y == 0 { luma(232) } else if d.rows.at(y - 1).style == "total" { luma(246) },
    table.header(..d.columns.map(c => strong(c.label))),
    ..d.rows.map(r => r.cells.enumerate().map(((i, c)) => {
      let body = if bold(r) { strong(c) } else { c }
      table.cell(
        stroke: if r.style == "total" { (top: 0.5pt + luma(120)) } else { (bottom: 0.3pt + luma(225)) },
        if i == d.indent { pad(left: r.level * 3mm, body) } else { body },
      )
    })).flatten(),
  )
]

#for n in d.notes [
  #v(2mm)
  #text(fill: luma(80), n)
]
