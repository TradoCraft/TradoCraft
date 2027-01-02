# Warehouses, numbering and delivery settings

**Purpose:** set up where stock is kept, understand how document numbers are formed, and decide what
happens when a delivery is planned on a day the customer is closed.

**Who can do it:**

| Task | Permission | Roles that have it |
|---|---|---|
| Warehouses, locations, units of measure | `inventory.admin` | admin |
| Delivery closure policy | `delivery.admin` | admin |
| Record customer closures (the days a customer is closed) | `closures.write` | admin, sales, sales_manager, support, dispatcher, logistics |

## What you can and cannot configure

| Item | Configurable in the app? |
|---|---|
| Warehouses and locations | Yes: **Inventory**, **Warehouses & UoMs** |
| Units of measure | Yes, same screen; see [[Attributes-and-Products]] |
| Delivery closure policy, GS1 company prefix | Yes: **Delivery Notes**, **Settings** |
| Put-away rules, minimum and maximum of picking locations, count plans | Yes, needs `inventory.admin`; see below and [[Purchasing-and-Inventory]] |
| Number sequences (prefix, start value, reset) | **No.** Fixed in the software; see below |
| Other stock settings (for example allowing negative stock) | **No.** Not configurable. Internal locations can never go negative |

## Warehouses and locations

**Where:** web app, **Inventory**, button **Warehouses & UoMs** (`/app/stock/warehouses`), tab
**Warehouses & Locations**. Anyone with `inventory.read` can view; creating and editing needs
`inventory.admin`. Flutter: **Stock**, **Warehouses**, with the buttons **New warehouse**, **New service van** and
**New location**.

A new company starts with one warehouse **MAIN** ("Main warehouse") with one location **MAIN**.

**Add a warehouse**

1. **+ New warehouse**.
2. **Code** and **Name** are required. **Kind** is **Warehouse** or **Service Van**. For a van, choose the
   **Assigned user** (the technician).
3. Leave **Active** ticked and **Save warehouse** ("Saved warehouse CODE").

A new warehouse gets one default location (`MAIN`, for a van `VAN`).

**Add a location:** on the warehouse row press **+ Location**, enter the **Code** (required) and
optionally a **Name**, **Save location**.

**Pick order and zone**: under **Inventory**, warehouses, click a location (in the web app: its edit button) to edit its name, **Zone** and **Pick order**. Pick lists go through the
locations from the lowest pick order to the highest; 0 means none and comes last. A zone lets the planner make
one pick list per part of the warehouse.

**Type and limits**: the same dialog sets what the location is for.

| Type | What it does |
| --- | --- |
| **Receiving** | Goods arrive here and are listed under **Put away**. Among stock with the same expiry date, orders take it from here last |
| **Storage** | Goods can be put away here, and picking locations are filled from here |
| **Picking** | Goods can be put away here too. Among stock of a warehouse with the same expiry date, orders take it from here first. With a minimum and maximum it is filled from storage; see [[Purchasing-and-Inventory]] |
| **Packing**, **Shipping** | A label only; goods are not put away here |
| **Quarantine** | Stock counts as on hand but not as available. It cannot be reserved, shipped or used. It can be scrapped or moved out |

A location that holds reserved stock cannot become a quarantine location. **Most stock units**, **Most weight** and **Most volume** limit
what is put away there, and the two switches say whether different products, or different lots of a product, may lie together.
Only put-away and filling picking locations keep to these; an ordinary transfer, receipt or count does not. A product without a weight or
size in its product data does not count for that limit, but always counts for the units.

**Labels for locations** (Flutter app only): every location has a **Code to scan**. Unless you choose another, it is
the code of the warehouse, a hyphen and the code of the location. **Print labels** on a warehouse makes a file with a
label for its locations, for a label printer or for an A4 sheet with 3 × 8 labels. The stock screen of a product has
the same button for the product, its lots and its serial numbers. See [[Barcodes-and-Scanning]].

**Put-away rules:** **Inventory**, **Put away**, **Put-away rules** (changing them needs `inventory.admin`). A rule sends a product, a product
family or everything to one location or to any place in a zone. The rule for the product goes first, then the one for its
family, then the one for everything; among rules for the same goods the lowest **Order** goes first. What finds no
place by a rule goes where the product already is, if it fits there. Otherwise no place is proposed and you choose one.

**Deactivate:** use **Deactivate** on the warehouse or location (and **Activate** to bring it back).
Nothing is deleted. It is refused with "the warehouse still holds stock; move it out first" (or "the
location still holds stock...") until the stock is moved out. A warehouse also stays active while goods are on their way to or from it. **Show inactive** lists deactivated ones.

Good to know:

- A service van is a warehouse of its own, so refilling a van is an ordinary transfer. Vans do not count
  as available stock for orders.
- Stock moves can never take an internal location below zero.
- Reversing a move that would take stock below what is reserved for orders needs `inventory.admin`
  and a force flag.
- Stock counts are on the **Cycle Counts** page. Counts can be planned per warehouse, see
  [[Purchasing-and-Inventory]]. Background:
  [ADR 0019](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0019-inventory-stock-ledger.md).

## Number sequences

Every document number is allocated from a per-company, per-year sequence. Numbers are gapless: if a
save fails, the number is not used. A new year starts again at 1. The formats are fixed:

| Document | Format | Example |
|---|---|---|
| Opportunity | `O<year>-<5 digits>` | O2027-00001 |
| Quotation | `Q<year>-<5 digits>` | Q2027-00001 |
| Sales order | `SO<year>-<5 digits>` | SO2027-00001 |
| Delivery note | `DN<year>-<5 digits>` | DN2027-00001 |
| Purchase order | `PO<year>-<5 digits>` | PO2027-00001 |
| Goods receipt | `GR<year>-<5 digits>` | GR2027-00001 |
| Supplier invoice (internal number) | `SI<year>-<5 digits>` | SI2027-00001 |
| Production order | `MO<year>-<5 digits>` | MO2027-00001 |
| MRP run | `MRP<year>-<5 digits>` | MRP2027-00001 |
| Ticket | `T<year>-<5 digits>` | T2027-00001 |
| Repair | `R<year>-<5 digits>` | R2027-00001 |
| Field job | `J<year>-<5 digits>` | J2027-00001 |
| Service contract | `SC<year>-<5 digits>` | SC2027-00001 |
| Incoming parcel | `PK-<year>-<5 digits>` | PK-2027-00001 |
| Stock count | `CNT-<year>-<5 digits>` | CNT-2027-00001 |
| Count of serial numbers | `SNC-<year>-<5 digits>` | SNC-2027-00001 |
| Pick list | `PL<year>-<5 digits>` | PL2027-00001 |
| Wave (pick lists made together) | `WV<year>-<5 digits>` | WV2027-00001 |
| Recall | `RCL-<year>-<5 digits>` | RCL-2027-00001 |
| Transfer between warehouses | `TR-<year>-<5 digits>` | TR-2027-00001 |
| Customer invoice | `INV-<year>-<6 digits>` | INV-2027-000001 |
| Customer credit note | `CN-<year>-<6 digits>` | CN-2027-000001 |
| Payment run | `PAY<year>-<5 digits>` | PAY2027-00001 |
| Fixed asset | `FA<year>-<5 digits>` | FA2027-00001 |
| Journal entry | `<journal code>/<year>/<5 digits>`, a sequence per journal | SAL/2027/00001 |
| Knowledge base entry | `KB-<5 digits>` (no year, never resets) | KB-00001 |

There is no screen or API to change prefixes, formats or counters. If you must continue an existing numbering scheme (for example after migrating from another
system), that is a one-off job for the integrator at database level; **not documented yet**.
Customer invoices and credit notes are numbered when they are posted, and the number is unique; the
year used is the document date. Source:
[`crates/core/src/numbering.rs`](https://github.com/TradoCraft/TradoCraft/blob/main/crates/core/src/numbering.rs).

## Delivery closure policy

Customers can be recorded as closed on certain days (holidays, collective leave, stocktaking, works).
When a delivery date is planned, TradoCraft checks them, and one company setting decides what happens.

**Where:** web app, **Delivery Notes**, button **Settings** (`/app/delivery/settings`), needs
`delivery.admin`. Flutter: **Deliveries**, the settings button. There the choices are called **Warn only**, **Needs a
reason and the right to override** and **Not allowed**.

Choose one under **Closure policy** and save ("Saved delivery settings."):

| Policy | What happens when a delivery is planned on a day the customer is closed |
|---|---|
| **Warn** (default) | The date is saved, a warning banner is shown with the next open day, and the delivery note remembers it. |
| **Override** | Refused (conflict `closure_override_required`) unless the user has `delivery.override_closure` (admin, sales_manager, logistics) and gives a reason, which is stored and audited. |
| **Block** | Always refused (`customer_closed`), naming the next open day. |

Only recorded closures count; weekends and public holidays are not modelled. Editing something else on a
date that was already accepted is not refused again, and shipping does not check again. Closures are
entered on the customer (the "Closed days" in the customer form) by people with `closures.write`.
Background: [ADR 0032](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0032-customer-closures.md)
and [ADR 0035](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0035-delivery.md).

**GS1 company prefix**: under **Deliveries**, settings. Fill it in (4 to 12 digits, from your GS1 membership) if TradoCraft should make
SSCCs for the labels of your packages. Leave it empty if you scan the SSCCs of your carrier or use none.

## Common problems

- **The warehouse cannot be deactivated.** It still holds stock; move it out first.
- **"Select a warehouse first."** Adding a location needs a warehouse to be chosen.
- **Planned delivery date refused.** The customer is closed that day and the policy is Override or Block;
  pick the next open day or, with Override, have someone with the right enter a reason.
- **Someone asks to change the next quotation number.** Not possible in the app; see above.
- Daily stock and purchasing work is described in [[Purchasing-and-Inventory]].
