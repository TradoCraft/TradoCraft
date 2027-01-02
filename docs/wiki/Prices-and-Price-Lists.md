# Prices and price lists

**Purpose:** set up the price zones your customers are priced in, keep zone prices up to date, and
publish printable price lists as PDF or Excel.

**Who can do it:**

| Task | Permission | Roles that have it |
|---|---|---|
| Price zones, zone prices, bulk price changes | `prices.write` | admin, product_manager |
| See price lists and render them | `price_lists.read` | admin, product_manager, sales, sales_manager, viewer |
| Design price lists (chapters, items, zones, export profiles) | `price_lists.write` | admin, product_manager |
| Price a quotation on an earlier price date | `prices.backdate` | admin, sales_manager |

See [[Users-Roles-and-Modules]] for how to give people these roles. Price lists belong to the
Products module; if it is switched off, none of this is available.

## Price zones

A price zone is a price level (for example "Domestic", "Export" or "Dealer"). A product has a dated price per zone, and
customers are assigned a zone.

**Where:** web app, **Admin**, then **Price zones** (`/app/admin/zones`). Flutter: Administration,
**Price zones**.

1. Press **New price zone**.
2. Fill in **Code**, **Name**, **Sort order**, and optionally **Default multiplier** ("Relative to the
   first zone, e.g. 1.15 = +15%") and **Rounding** (None, 0.01, 0.05, 0.10, 0.50, 1.00, 5.00, 10.00).
3. **Save** ("Saved"). The list shows each zone as "Sort order: 1 · x 1.15 (Rounding: 0.05)".

Notes:

- **Delete** is refused while prices, customers or a price list use the zone. Deactivating is not offered; edit the
  zone instead.
- The multiplier and rounding are defaults, not rules: in the Flutter app's product **Prices** tab, entering
  the first zone's price fills the other zones with `price x multiplier`, rounded, until you type over
  them. Imported zone prices are taken as they are in the file ([[Importing-Data]]).

## Zone prices from supplier prices

A zone can derive its prices from what the products cost at their suppliers. You set a percentage; TradoCraft
proposes the prices; nothing changes until you store them.

**Where:** **Admin**, **Price zones**, then **Supplier markups** on a zone (the percent button in the
Flutter app). Needs `prices.write` and `purchasing.read`; of the roles for people, only admin has both.

1. Fill in **Markup for every supplier (%)**, or leave it empty and press **Add a supplier** to set a
   markup for single suppliers only. A supplier's own markup replaces the general one.
   **Add a product family** sets a markup for the products of a family, from every supplier or from
   one. The most specific markup counts: family at a supplier, family, supplier, then the general one.
2. **Save markups**.
3. Choose **Prices start on** (empty: today; not in the past) and press **Show proposal**.
4. Check the table, then press **Store ... zone prices**.

How a price is worked out: the net price of the product's preferred supplier (list price at the minimum
order quantity, less the supplier's discount) plus the markup, rounded with the zone's **Rounding** (to
0.01 when the zone has none).

Notes:

- Only the preferred supplier counts. Products priced on request, without a supplier price on the start
  date, or priced in another currency than the company's are listed and left alone.
- Prices from indicative supplier prices are stored only when **Also use indicative supplier prices** is
  ticked.
- A zone price that already started on the chosen date is not changed; choose a later date.
- After importing a new supplier price list ([[Importing-Data]]), come back here to bring the zone prices
  in line. Stored prices are ordinary zone prices with their history.

## Zone prices

A zone price is a price per product and zone with a start date. A price change is a new dated row; old
rows stay, so quotations made earlier keep their price.

**Where:** open a product, then its **Prices** tab.

1. **Schedule price**: choose the **Price zone**, enter the **Unit price** and **Valid from**.
2. The price in force on a quotation's price date is the one with the latest start date on or before it.

### Correct or delete a planned price

A price that has **not started yet** (start date after today) can be corrected (**Correct price**: unit
price and start date) or deleted (**Delete**). A price that is or was in effect cannot; change it by
scheduling a new price with a later start date. The server refuses with a conflict message, and the
correction or deletion is written to the audit trail with the old and new values. See
[ADR 0084](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0084-price-flags-and-planned-price-corrections.md).

### Change many prices at once

**Web app, one product:** on its **Prices** tab, **Bulk price adjustment** opens a dialog:

1. **Adjustment**: Percent or Fixed amount; **Change** (negative to reduce); **Valid from**;
   **Rounding step**.
2. Optionally tick **Replace prices already planned for that date**. Without it, a date that already has
   a price is refused. With it, the change is computed from the price before the planned ones, so redoing
   a wrong bulk change gives the intended result.
3. **Price adjustment preview** shows, per zone, the current price, the new price and a status such as
   "Conflict". Check it, then **Apply adjustment** ("Updated N prices").

**Flutter app, many products:** in the **Products** list press **Bulk price change**.

1. Choose the zones (none selected means all) and a product family, or all products.
2. Enter a percentage or an amount (negative to reduce), what to **Round to**, and the start date.
3. **Preview** the result, then **Apply**.

Products without a price in a zone are skipped. Only active products are changed. Planned prices cannot be
replaced here.

For both: the start date must be today or later, and a change that would bring a price below zero is refused.

### Price flags on products

The product form has three independent checkboxes:

| Flag | Meaning |
|---|---|
| **Non-discountable** | No customer rebate and no manual line discount. |
| **Price on request** | The product has no list price; the salesperson must enter the price on each quotation, and a quotation with such a line cannot be sent. |
| **Price is indicative** | The zone price applies and rebates apply, the price cannot be overridden on the line, and the quotation prints it as indicative. A marker only. |

### Negative prices

Unit prices may be negative, on zone prices and quotation lines. The line total and discounts then work on the negative
amount: a 10 % discount on -125.32 gives -112.788 before rounding. A negative customer rebate
(down to -100) is a surcharge; a negative line discount is an extra charge.

## Price lists

A price list is a layout: titled chapters and groups, products in a fixed order, with the prices of
one zone, in the customer's language, as PDF and Excel. **A list never copies prices**; it looks them up
in the zone prices valid on the list's date when it is rendered, so a price change is a new dated zone
price and moving the list's date.

**Where:** web app, **Price Lists** (`/app/price-lists`). Flutter: **Price Lists**.

### Create a list

1. **+ New price list**.
2. **Code** (unique), **Name**, **Valid from** (YYYY-MM-DD) are required.
3. Optional presentation: **Accent color**, **Currency symbol**, **Footer text**, **Show logo**, **Show
   unit column**. The logo comes from [[Company-Settings]].
4. The three import options (**Import group levels (1-4)**, **Short position handling**, **Title
   conflict handling**) only matter for importing price list items; see [[Importing-Data]].
5. **Save price list**. **Settings** reopens this dialog; **Open** opens the editor; **Delete** removes the
   list and everything below it.

In the Flutter app the buttons are called **New price list** and **Edit layout**, and **Generate** makes all
files of the list at once, as PDF or Excel.

### The editor has three tabs

**Groups & Items**

- **Chapters & Groups** (**+ Add chapter**, and **+ Child** on a row for a subgroup): **Parent group** (empty for a top-level chapter), **Sort
  order**, a **Title** per content language, **Gap (mm)**, **Start on new page**, **Print title**. Groups
  nest up to four levels. A group with nothing printable in it is left out of the file.
- **Line Items** (**+ Add item**): choose the **Group**, the **Product**, and a **Sort key** (dotted, for
  example 10.2; `1.2` sorts before `1.10`). Flags per item: **Net price**, **Indicative price**, **Price on
  request**, **Hidden**. An optional description per language replaces the product name.
- Printing rules: a hidden item is not printed. An item is printed when it has a zone price or is flagged
  price on request; a price of zero or the flag prints ON REQUEST. Inactive products are not printed.
  An item with no description in the wanted language falls back along the language chain, then to the
  product name.

**Zones & Languages**

- Add the price zones the list is published for (order is print order). For each zone, switch on the
  languages it is published in; at least one must stay on. A zone cannot be deleted while a list is
  published for it.
- The languages offered are the company's content languages ([[Translations-and-Languages]]).

**Exports & Render**

- **Export Profiles** say which chapters go into one file: **Code**, **Name**, **File name template**
  (optional; the placeholder suggests `{list}_{zone}_{lang}_{code}`; `{name}` also works), **Sort order**, and the
  **Chapters** (leave empty for the whole list). A profile can select a group of any depth; it prints the
  group with everything below it. A group that a profile uses cannot be deleted; change the profile first.
- **Generate per chapter** creates one profile per group at a chosen depth that has none yet (**Group
  depth level**, 1 = chapters). It can be repeated safely.
- The **plan** lists every file to produce, per zone, language and profile, as **PDF** or **Excel
  (.xlsx)**, with a relative path. **Refresh plan**, then **Render** on a row downloads that file.
  The Excel file is one sheet with the group titles as rows.

Rendering uses the language labels and the company's document catalogue; see
[[Translations-and-Languages]] and [[Document-Templates]].

### Common problems

- **A product is missing from the printed list.** It is hidden, inactive, or has no zone price valid on
  the list's date and is not flagged price on request. The editor shows the flags per item.
- **The price is old.** Change the list's **Valid from** date, or schedule a new zone price whose start
  date is on or before it.
- **"Select a chapter/group first."** Items need a group; create a chapter first.
- **The group cannot be deleted.** It still has subgroups or items, or an export profile uses it.
  Remove the subgroups and items, or change the profile, first.
- **Not documented yet:** price comparison with an older list and increase markers are not built.

Design background: [ADR 0074](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0074-price-lists.md)
and [ADR 0012](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0012-rebates-price-dates-and-price-changes.md).
