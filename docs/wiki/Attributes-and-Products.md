# Attributes and products

**Purpose:** add your own fields to products (and to the site baseline), and maintain the product
settings an administrator is responsible for: units, media, safety stock and order multiple, and the
product configurator.

**Who can do it:**

| Task | Permission | Roles that have it |
|---|---|---|
| Attribute definitions, Site baseline types | `products.write` | admin, product_manager |
| Product media (upload, default, delete) | `products.write` | admin, product_manager |
| Units of measure | `inventory.admin` | admin |
| Configurator builder | `configurator.design` | admin, sales_manager, product_manager |

## Custom attributes

An attribute definition is a field you invent, for example "Motor power" or "Colour". Products carry
values for the definitions in scope **Product**; site baseline items (what a customer's site looks like)
carry values for the definitions of their own baseline type. Nothing about your trade is built in.

**Where:** web app, **Admin**, then **Attributes** (`/app/admin/attributes`). Flutter: Administration,
**Attributes**.

1. Press **New attribute**.
2. Fill in:
   - **Key**: lowercase letters, digits and underscores, starting with a letter, at most 64 characters.
   - **Label**: the name people see.
   - **Type**: Number, Range, Select, Text or Yes/No.
   - **Unit** (for Number and Range), for example `kW`.
   - **Scope**: **Product**, or one of your baseline item types.
   - **Sort order** and **Active**.
   - **Options** (only for Select): each with a **Value** and a **Label**, at least one, values unique.
3. **Save** ("Saved").

What the types are for: a **Range** records a minimum and maximum (for example a dial size a product fits),
a **Number** one value, **Yes/No** a switch. The product's own **Suitability** tab ("Site suitability")
is where the values of the active Product-scope attributes are entered for each product.

Rules you will meet:

- **Key, Type and Scope are fixed** once values are stored under the definition. Label, unit, options,
  sort order and Active can always be changed. Shrinking the options does not recheck stored values.
- **Delete** is refused while the definition is in use. The message tells you to deactivate it instead:
  untick **Active** and save. An inactive definition is no longer offered for entry.
- Product attributes can be imported and exported as columns named `attr_` and the key ([[Importing-Data]]).
- For fields of your own on customers, contacts and suppliers use [[Custom-Fields]].
- A Yes/No attribute cannot have a unit.

### Site baseline types

**Admin**, then **Site baseline types** defines the kinds of item a site can contain (for example "dial"
or "bell group"), with the parent types each may sit under. It uses the same permission. A type that has
items, attribute definitions, or is allowed as a parent by another type cannot be deleted: deactivate it.
This is part of the site-baseline feature for opportunities; see
[ADR 0068](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0068-site-baseline-and-product-suitability.md).
The rules that compare baseline attributes with product attributes (the **Product matches** on an opportunity)
have no screen. An integrator sets them through the API or with a pack ([[Integrator-Guide]]).

## Units

Each product has a **Unit** text (default `pcs`). This is its **stock unit**. It cannot be changed after
the product has stock moves.

Units of measure used on stock moves and orders are master data shared by all companies on the server:

1. **Inventory**, then **Warehouses & UoMs**, tab **Units of Measure**, **+ New UoM** (needs `inventory.admin`).
2. Enter **Code**, **Name**, **Category** (Unit, Weight, Length, Area, Volume, Time) and **Base factor**:
   the size of the unit in the category's base unit (kg is 1, g is 0.001).
3. Units in the category **Unit** (pcs, set, box) never convert by themselves. If a product is stocked in
   pieces and sold by the box, give it a product-specific unit: open the product's stock page,
   **Alternate Units of Measure**, add the unit and its factor (a box of 12 is 12), **Save UoMs**.

A move or order line in a unit that cannot be converted is refused with a message naming both units;
nothing is guessed. See [ADR 0019](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0019-inventory-stock-ledger.md).

## Barcodes

A product can have several barcodes, for example one for the piece and one for the box. You add them on the product
form in the Flutter app; the web form shows and changes only the main **Barcode**. The steps and the rules are in
[[Barcodes-and-Scanning]].

## Safety stock, reorder levels and order multiple

These planning fields on the product feed material requirements planning (the **MRP** page):

| Field | Meaning |
|---|---|
| **Reorder minimum** / **Reorder maximum** (web: **Reorder min**, **Reorder max**) | The minimum is a floor; a proposal tops stock up to the maximum when it is set. |
| **Safety stock** | A floor the planner keeps. The floor used is the larger of safety stock and reorder minimum. |
| **Order multiple** | Proposals are rounded up to a multiple of this (more than 0, at most 4 decimals). |
| **Lead time (days)** | Used to date a proposal; for a bought product the preferred supplier's lead time and minimum order quantity win. |

Where: both the web and the Flutter product forms have all of them (**Safety stock**, **Order multiple**).
Both forms keep the other form's values when you save.
See
[ADR 0091](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0091-material-requirements-planning.md)
and [[Production-and-Planning]].

## Product media

Pictures, videos and 3D models for a product, shown on the product screen and (the default picture) on
quotation and order confirmation PDFs.

1. Open the product, tab **Media** (Flutter: **Pictures & videos**).
2. Optionally type a **Caption for new media**, then choose a file with **Upload image, video, or GLB model**.
3. The first file becomes the **Default** media. Use **Edit media** to change the caption or make another
   file the default (you cannot unset the default; choose another file instead). **Delete** removes a file;
   if it was the default, the oldest remaining file becomes the default.

Accepted: JPEG, PNG, WebP, SVG (checked for scripts and outside references), MP4, WebM and GLB models.
The type is read from the file's content, not its name. Images are limited to 12 MB; videos and models to
64 MB. Only JPEG, PNG and SVG pictures are printed on documents (at 14 mm); a picture that cannot be
loaded is skipped and never stops a document. See
[ADR 0096](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0096-product-media-and-3d-viewer.md).

## Product configurator (admin parts)

An administrator describes a configurable product as a *model* with *revisions*; salespeople then run it
and turn a configuration into a quotation.

**Where:** web app, **Admin**, button **Configurator builder** (needs `configurator.design`;
`/app/configurator/builder`). The Configurator module must be on ([[Users-Roles-and-Modules]]).

- **New model**: **Code**, **Name**, **Description**, optionally a **Product**. **Import model JSON**
  creates a draft from an exported model.
- A model has **Revisions** with a status of draft, active or obsolete. Only one draft and one active
  revision exist per model. **New revision** can copy from an existing one.
- The revision editor has the tabs **General**, **Fields**, **Lookup tables**, **Formulas**, **Outputs** and
  **Validation**. **Check formula** tests an expression; the **Function reference** lists the formula
  functions. **Save revision** keeps a draft even with problems (they are listed under "Validation
  problems"); **Activate revision** is refused while problems remain, and marks the previous active
  revision obsolete. **Export JSON** gives the model back.
- A model has **Available to users** to switch it off without deleting it.
- **Read purchase prices** (tab **General**) lets the formulas use the list price and net price of a product's
  supplier. Everyone who uses the configurator then sees values computed from purchase prices. You need
  `purchasing.read` as well to save or activate such a revision.
- **Alternative solutions**: a model can offer up to eight ways to meet the same inputs, for example a cheap and
  a sturdy one. Each has an id, optionally a condition and a score. The user sees them next to each other; a
  solution without errors is recommended before one with errors, and among those the one with the highest score.
  The user may choose another. In the Flutter app you edit them on
  the **General** tab; in the web app only as JSON.

In the Flutter app the button is **Design configurators** and the tabs are **General**, **Fields & layout**,
**Tables**, **Computed values**, **Output rules**, **Checks**, **Test** and **Import/export**. On **Test** you try the
draft before you activate it.

Writing the formulas is a design task beyond this page; the language and the definition format are
documented in [ADR 0034](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0034-configurators.md).

## Common problems

- **"The key must be lowercase letters, digits and underscores..."** Fix the key; it cannot be renamed later.
- **An attribute will not delete.** It is in use. Deactivate it.
- **A product is missing from a price list or report.** See [[Prices-and-Price-Lists]].
- **Safety stock vanished.** Check that it was entered on the product; the web and Flutter forms both show it.
