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

// Where the amounts begin: the columns before are repeated when a report is too wide.
#let lead = d.columns.position(c => c.align == "right")
#let amounts = d.columns.len() - lead
#let many = amounts > 4

// How many amounts fit next to the names, by the longest one.
#let longest = calc.max(9, ..d.rows.map(r => calc.max(..r.cells.slice(lead).map(c => c.len()))))
#let size = if d.columns.len() > 9 { 6.5pt } else { 8.5pt }
#let width = longest * 0.48 * size + 6pt
#let fitting = if many { calc.max(1, calc.floor((269mm - 130pt) / width)) } else { amounts }

#let part(from) = {
  let shown = range(lead) + range(from, calc.min(from + fitting, d.columns.len()))
  let bold(r) = r.style != "plain"
  table(
    // The indented column holds the longest text and takes the space that is left.
    columns: shown.map(i => if i == d.indent { 1fr } else if many and i >= lead { width } else { auto }),
    align: shown.map(i => if d.columns.at(i).align == "right" { right } else { left }),
    inset: (x: if many { 2.5pt } else { 3.5pt }, y: 2.6pt),
    stroke: none,
    fill: (_, y) => if y == 0 { luma(232) } else if d.rows.at(y - 1).style == "total" { luma(246) },
    table.header(..shown.map(i => {
      // From and to date of a column below each other.
      set text(hyphenate: true)
      strong(d.columns.at(i).label.replace(" - ", " -\n"))
    })),
    ..d.rows.map(r => shown.map(i => {
      let c = r.cells.at(i)
      let body = if bold(r) { strong(c) } else { c }
      table.cell(
        stroke: if r.style == "total" { (top: 0.5pt + luma(120)) } else { (bottom: 0.3pt + luma(225)) },
        if i == d.indent { pad(left: r.level * 3mm, body) } else { body },
      )
    })).flatten(),
  )
}

#if d.rows.len() == 0 [
  #text(fill: luma(100), l.empty)
] else {
  for (n, from) in range(lead, d.columns.len(), step: fitting).enumerate() {
    if n > 0 { pagebreak() }
    part(from)
  }
}

#for n in d.notes [
  #v(2mm)
  #text(fill: luma(80), n)
]
