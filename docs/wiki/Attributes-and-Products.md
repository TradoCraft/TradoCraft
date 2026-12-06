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
- A Yes/No attribute cannot have a unit.

### Site baseline types

**Admin**, then **Site baseline types** defines the kinds of item a site can contain (for example "dial"
or "bell group"), with the parent types each may sit under. It uses the same permission. A type that has
items, attribute definitions, or is allowed as a parent by another type cannot be deleted: deactivate it.
This is part of the site-baseline feature for opportunities; see
[ADR 0068](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0068-site-baseline-and-product-suitability.md).
**Not documented yet:** the product-matching rules that compare baseline attributes with product
attributes (an administrator-defined rule list); they are described in that ADR but the matching-rule
screen was not verified for this guide.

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

## Safety stock, reorder levels and order multiple

These planning fields on the product feed material requirements planning (the **MRP** page):

| Field | Meaning |
|---|---|
| **Reorder minimum** / **Reorder maximum** | The minimum is a floor; a proposal tops stock up to the maximum when it is set. |
| **Safety stock** | A floor the planner keeps. The floor used is the larger of safety stock and reorder minimum. |
| **Order multiple** | Proposals are rounded up to a multiple of this (more than 0, at most 4 decimals). |
| **Lead time (days)** | Used to date a proposal; for a bought product the preferred supplier's lead time and minimum order quantity win. |

Where: the **Flutter** product form has all of them (**Safety stock**, **Order multiple**). The web product form has
Reorder min, Reorder max and Lead time, but **no field for Safety stock and Order multiple, and
saving a product in the web app sends them empty, which clears values entered in the Flutter app**.
Until this is fixed, edit products that use these two fields in the Flutter app only. See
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

Writing the formulas is a design task beyond this page; the language and the definition format are
documented in [ADR 0034](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0034-configurators.md).

## Common problems

- **"The key must be lowercase letters, digits and underscores..."** Fix the key; it cannot be renamed later.
- **An attribute will not delete.** It is in use. Deactivate it.
- **A product is missing from a price list or report.** See [[Prices-and-Price-Lists]].
- **Safety stock vanished.** See the warning above about saving in the web app.
