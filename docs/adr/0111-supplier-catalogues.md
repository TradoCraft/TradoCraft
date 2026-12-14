# 0111 — Supplier catalogues: dated price breaks, price flags, specifications and their import

**Status:** Accepted and implemented (extends [ADR 0031](0031-purchasing.md), [ADR 0034](0034-configurators.md),
[ADR 0067](0067-data-import-framework.md) and [ADR 0100](0100-import-translations-zone-prices-price-list-items.md))

**Context.** Many companies sell, install or build with products they buy. What they know about
those products arrives from the supplier as a spreadsheet: the supplier's code, a description, a
list price, a few markers (net, on request, indicative), sometimes quantity breaks, and a block of
technical columns. A configurator (ADR 0034) that chooses among such products needs exactly that
data: the specifications to decide what fits, and the supply terms to decide what is preferable.

Today the pieces do not reach each other:

* `purchasing.supplier_products` holds one price per supplier and product, without a start date,
  quantity breaks or markers. Entering it is manual, one product at a time.
* Product attributes (the specifications) can only be edited per product through
  `PUT /products/{id}/attributes`. No import writes them.
* The catalogue snapshot a configurator evaluates against (`catalog_snapshot`) carries code, name,
  family, unit, active flag and attributes. Nothing about supply.
* Supplier prices are read by MRP only (preferred supplier, minimum quantity, lead time).

A second concern is where rules live. The public code must make a supplier catalogue *possible*
without knowing any supplier, sector or file layout. Which columns a supplier's file has, which
attributes matter and how a configurator uses them is the integrator's own data: saved import
mappings, attribute definitions and configurator definitions, kept outside this repository.

**Decision.** Everything below is generic. No table, column, function or seed row names a
supplier, a product kind or a sector.

### 1. Supplier products keep their role and gain terms

`purchasing.supplier_products` stays the link between a supplier and a product, one row per
(company, supplier, product). Additive columns:

* `price_on_request`, `price_is_indicative`, `non_discountable` (booleans, default false). They
  mean on the buying side what ADR 0084 defines on the selling side: no list price exists; the
  list price is a guide; the supplier's discount does not apply.
* `order_multiple numeric(15,4)` (null: none) next to `moq`.
* `url text` (default empty): the supplier's page or datasheet for the product, shown as a link.
  `https` only.

`purchasing.suppliers` gains `discount_percent numeric(5,2)` (default 0): the discount the
company receives on that supplier's list prices.

The `unit_price` column is dropped; prices move to section 2. The API keeps a `unit_price` field
on a supplier product, so existing clients keep working:

* reading returns the list price in effect today at the minimum order quantity (null when none);
* writing it stores a price that starts today at the minimum order quantity, replacing a row with
  the same start date and quantity.

### 2. Dated prices with quantity breaks

`purchasing.supplier_prices (id, company_id, supplier_product_id, valid_from date, min_quantity
numeric(15,4), unit_price numeric(15,4), created_by, created_at)`, unique on
`(supplier_product_id, valid_from, min_quantity)`. The currency is the supplier product's.

* The rows that share a `valid_from` are one **price set**. The set in effect on a date is the one
  with the latest `valid_from` on or before it. A new set replaces the previous one entirely, so a
  supplier that drops a quantity break does not leave the old break behind.
* Within a set, the price for a quantity is the row with the largest `min_quantity` at or below
  it. A quantity below every break has no list price.
* The **net price** is the list price less the supplier's `discount_percent`, unless the supplier
  product is `non_discountable`. One pure function in `tradocraft_purchasing` answers
  `(supplier product, quantity, date) -> {list, net, valid_from} | none`; nothing else computes it.
* Rows follow the rule of ADR 0012 and ADR 0084: a set that is or was in effect is never edited
  or deleted; a set that has not started can be corrected or deleted.
* The migration turns every existing `unit_price` into one row (`valid_from` = the row's creation
  date, `min_quantity` = its `moq`).

Routes: `GET /suppliers/{id}/products/{product_id}/prices` (all sets, newest first),
`PUT .../prices` (one set: a start date and its breaks), `DELETE .../prices/{valid_from}`
(planned sets only) and `GET .../price?quantity=&date=` (the list and net price of a quantity on a
date; 404 when none applies). Reading needs `purchasing.read`, writing `purchasing.write`; changes
are audited on the supplier product.

Consumers: a purchase order form asks `GET .../price` for the default of a new line (still
editable; nothing for a `price_on_request` product). A purchase order made from a planning
proposal takes the net price of the proposed quantity. MRP reads the minimum quantity, the lead
time and now also the supplier's order multiple, which wins over the product's.

### 3. Imports

Three additions to the import framework. All of ADR 0067 applies: upsert on the key, only the
columns of the file are touched, dry run, all or nothing, saved mappings, fixed values (ADR 0100),
row filters (ADR 0102).

**`supplier_products`.** Key: `supplier_code` + `product_code`. Columns:
`supplier_product_code`, `supplier_product_name`, `currency`, `moq`, `order_multiple`,
`lead_time_days`, `is_preferred`, `price_on_request`, `price_is_indicative`, `non_discountable`,
`url`. Needs `purchasing.write`.

**`supplier_prices`.** Key: `supplier_code` + `product_code` + `valid_from` + `min_quantity`.
Column: `unit_price`. `min_quantity` defaults to the supplier product's `moq`. A row that would
change a price of a set that is or was in effect, or add a break to it, is a row error. A set that
has not started gains breaks and has prices corrected. An import deletes nothing (ADR 0067), so
unlike `PUT .../prices` it does not remove the breaks of a planned set that a file leaves out.
Needs `purchasing.write`.

In both, a supplier's own file usually has no code of ours. The optional column
`product_code_type` says whose code `product_code` holds: `own` (the default) or `supplier`. With
`supplier` the row names the product that supplier already sells under that code, or the product
that carries the code as an external reference (ADR 0103) whose source is the supplier's code. A
code that names none, or more than one, is a row error. `supplier_code`, `product_code_type` and
`valid_from` are typically fixed values of the mapping, since they hold for the whole file.

`product_code_type` and `min_quantity` are part of what a row identifies but have a default. The
import framework therefore gains *optional key columns* (`Importable::OPTIONAL_KEY_COLUMNS`): their
trimmed values follow the key columns in the key, and a file need not have them. Rows that turn
out to name the same record in two ways are refused by the entity.

**Attribute columns on `products`.** A column family `attr_<key>` (like the per-language families
of ADR 0100) writes product attributes. `<key>` must have an attribute definition of scope
`product`; the definition gives the kind and the unit, and validates the value as the attribute
editor does. A `range` is written `min..max`. A blank cell removes the attribute; attributes the
file has no column for are untouched. The export writes one column per defined key that occurs.
This keeps a technical sheet, which has one column per specification, importable without
reshaping it.

The framework gains *keyed column families* for this (`Column::per_key`, next to the per-language
ones): a field `<prefix>_<key>` with a snake_case key is known to the binding, and the entity
decides which keys exist. A column whose key has no active definition refuses the whole run,
since nothing says how to read it. The keys with their label and a hint on how to write a cell
are part of the entity listing (`ImportDescription.families`, filled per company by
`Importable::family_members`), so a mapping screen offers every defined attribute as a field and
pairs a file column named after a key or a label. The unit written is the definition's. An
attribute change is audited with the product's `updated` event, which lists the keys.

A supplier's price list is thus loaded with saved mappings over the same file: `products`
(creating what is new, with the supplier's code as an external reference, ADR 0103, and the
technical columns as attributes), then `supplier_products`, then `supplier_prices`. A company
that resells at the supplier's list price adds the existing `zone_prices` import. The mappings are
the integrator's; the importer knows no supplier's layout.

### 4. Supply terms in the configurator catalogue

The catalogue snapshot gains, per product, a `supply` record for the preferred supplier product
(the first by `is_preferred`, then by supplier code): `supplier`, `supplier_code` (the supplier's
code for the product), `lead_time_days`, `moq`, `order_multiple`, `price_on_request`,
`price_is_indicative`, `non_discountable`. It is null for a product nobody supplies. Formulas and
`product_filter` read it as `product(code).supply.lead_time_days` or `p.supply.moq`; field access
on null is null, as everywhere in the language. `product(code).suppliers` lists the same record for
every supplier of the product.

Purchase prices are held back by default: sales users evaluate configurators and must not see
them (ADR 0004 lists hidden purchase prices as a goal). A definition opts in with
`"catalog": {"purchase_prices": true}`. Only then do the supply records carry `list_price` and
`net_price` (at the minimum order quantity, on the evaluation date, in the supplier product's
`currency`, which is added too). Saving or activating such a revision needs `purchasing.read` in
addition to `configurator.design`. The type checker refuses `list_price` and `net_price` in a
definition that has not opted in, so a formula cannot read them by accident.

Evaluation stays pure and gives every user the same result: what a revision may read is a
property of the revision, never of who runs it.

As implemented: `supplier` is the supplier's code, or its name when it has no code.
`order_multiple` is null when there is none; `list_price` and `net_price` are null for a product
priced on request or without a price for the minimum order quantity on the day. The evaluation
date is today, so a saved configuration that is evaluated again reads
the prices of that day. The permission is checked wherever a definition is stored (creating a
configurator with a definition, saving a draft, importing) and on activation; a draft copied from
a revision that reads prices can be made by any designer, since that revision already shows them
to everyone, but it still takes `purchasing.read` to save or activate it. The formula check of
the editor without a definition accepts the price fields, as it accepts every unknown name.

### 5. Screens

The supplier product editor (Flutter and web) shows the terms, the link and the price sets with
their breaks, and marks the set in effect. The import screen lists the two new entities. The
configurator builder shows the `supply` fields in its name completion and a notice on a revision
that reads purchase prices. In the Flutter builder the formula editor offers the fields of a
product after `p.` and `product(...).` and those of the supply record after `.supply.` and
`.suppliers[n].`; the option is a switch on the General tab whose text is the notice. The web
builder, which edits the document as JSON and has no completion, has the same switch and notice.

Price sets are edited one at a time: the start date and a row per quantity break. A set in
effect or past is shown without actions; a planned one can be edited or deleted. The single
"unit price" field of the editor stays as a shortcut for a price that starts today, and may be
left empty. Dates in a path or query are described as plain `YYYY-MM-DD` text in the OpenAPI
document, since generated clients write a date-time otherwise.

The markups of a zone (section 6) are edited from the price zone list of the administration, in
the web app and the Flutter app, for a user with `prices.write` and `purchasing.read`: the
percentages, the start date, the proposal as a table and a button that stores it.

### 6. Zone prices from supplier prices

An administrator can set, per price zone, the percentage added to supplier prices
(`pricing.zone_supplier_markups`): one markup for every supplier and, where needed, another for
a single supplier, which replaces it. A zone without any markup takes no part. The public
version provides the mechanism; the percentages are the installation's data.

A markup can also be set for a **product family**, for every supplier or for one
(`family_id` on the same table; `families` in the request and the answer, each with `family_id`,
an optional `supplier_id` and `markup_percent`). For a product the most specific markup counts:
its family at its preferred supplier, its family, its preferred supplier, then the markup for
every supplier. A family comes before a supplier because margins usually differ by kind of
product more than by source. A product without a family only has the last two. Families have no
hierarchy, so there is nothing to inherit. Deleting a family or a supplier deletes its markups.

* **Base.** The net price of the product's **preferred** supplier, at the minimum order quantity,
  from the price set in effect on the start date: the list price less the supplier's discount,
  or the list price for a non-discountable product. Another supplier's price is never used, also
  not when the preferred supplier has none.
* **Price.** `net x (100 + markup) / 100`, rounded half away from zero to the zone's rounding
  step, or to 0.01 when the zone has none. The zone's default multiplier is not involved: it
  relates zones to each other when prices are typed, the markup relates a zone to purchase
  prices.
* **Proposal, then stored.** `GET /price-zones/{id}/supplier-price-proposal?valid_from=` lists,
  for every active product whose preferred supplier has a markup in the zone, the net price, the
  markup, the proposed price, the zone price in effect and a status. `POST` on the same path
  stores the proposed prices as ordinary dated zone prices (ADR 0012), for all products of the
  proposal or for the ones named. Nothing is derived on its own: a newly imported catalogue
  changes no sales price until someone applies the proposal, and a quotation keeps reading zone
  prices and their history.
* **What is not priced.** Products priced on request, without a supplier price on the start
  date, or with a supplier price in another currency than the company's are listed with that
  status and skipped. A price from an indicative supplier price is stored only when asked for
  (`include_indicative`).
* **History.** The start date is today or later. A zone price that already started on the start
  date is never edited (status `fixed`; choose a later date); one planned for it is corrected.
  Each stored price is audited on the product with the supplier, net price and markup it came
  from.
* **Permissions.** All four routes need `purchasing.read` and `prices.write`, since they show
  purchase prices and write sales prices.

**Consequences.**

* A supplier's catalogue, with prices and specifications, is loaded and refreshed from the
  supplier's own file, and a configurator can choose among the products by what they are and by
  how they are supplied.
* The public version gains no sector knowledge. An integrator delivers attribute definitions,
  import mappings and configurator definitions.
* A definition that opts in to purchase prices can leak them through a shown value, a comment or
  a warning text. That is the designer's responsibility; the extra permission and the builder's
  notice make the choice deliberate, they do not prevent it.
* The snapshot grows by one query over supplier products, and one more over prices for revisions
  that opt in.
* Dropping `unit_price` is a schema change of a pre-1.0 release; the API field remains.

**Not decided here.** Each is a separate record, in this order:

1. More on sales prices from supplier prices (section 6 has the markup per zone, supplier and
   product family): a standard cost from a supplier price, and sales prices in formulas.
2. Alternative solutions in a configurator: several candidate line trees with a score and a
   recommended one. Decided in [ADR 0112](0112-configurator-alternative-solutions.md).
3. A repeatable loader for an integrator's pack (definitions, attribute definitions, mappings):
   decided in [ADR 0113](0113-integrator-packs.md). Machine sign-in for external tools:
   decided in [ADR 0114](0114-service-accounts-and-access-keys.md).
4. Replacing the bell motor derivation of ADR 0068 (`configurator::motor`, the seeding migration
   and the tower import) by a generic rule whose tables an integrator supplies.

Also left out: converting currencies, supplier prices per customer or project, and running
several mappings over one file in one step.
