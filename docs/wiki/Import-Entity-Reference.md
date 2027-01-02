# Import entity reference

**Purpose.** Look up the columns, the key and the rules of each importable entity before you prepare a file. How the import works (dry run, upsert, limits, order) is in [[Importing-Data]].

The column names below are taken from the code (`crates/imports/src/registry.rs` and the entity crates). Names are not case-sensitive and may be in any order; the examples use CSV. Values such as `STANDARD`, `MAIN` and `A-01` are placeholders: use the codes of the target company.

**Reading the tables.** "New needs value" means a new record cannot be created without it; an update may leave it out. The **key** is what decides between update and create. For a key of several columns every column must be in the file, except the optional ones: `product_code_type`, `min_quantity` and `analytics`.

General rules for all entities: dates are written `YYYY-MM-DD` (date cells of a spreadsheet are read as dates); decimals accept `,` or `.`; booleans accept `true/false/1/0/yes/no/y/n`; surrounding spaces of codes are ignored. You can list the entities and their columns in the app (mapping step), or through `GET /imports/entities`.

Entities that can keep the old system's id (`external_id`, `external_source`, see [[Importing-Data]]): customers, products, contacts, suppliers.

Entities that can have custom fields (`cf_<key>` columns, one per custom field the company defined): customers, contacts, suppliers, products. The column is written `cf_` and the key of the field (`cf_service_region`), is accepted in a file and in a mapping like any column of the entity, and is part of the export. The cell rules follow the kind of the field and are listed in [[Importing-Data]]. A `cf_` column of a field that is not defined (or is retired) is a header error, and the other entities refuse `cf_` columns.

## customers

Key: `code`. Permission: `customers.write`. Terms (price zone, discount, payment terms) belong to the **active company**.

| Column | New needs value | Rules and default for a new record |
|---|---|---|
| `code` | yes (key) | trimmed |
| `name` | yes | |
| `vat_number` | no | checked when added or changed (VAT number rules for the country) |
| `email`, `phone` | no | |
| `street`, `postal_code`, `city` | no | empty |
| `country_code` | no | 2 letters, stored upper case; default the company's country |
| `language` | no | an ISO 639-1 code, stored lower case; a code with a country such as `nl_BE` is read as `nl`; default `nl` |
| `active` | no | boolean; default `true` |
| `price_zone_code` | yes | code of a price zone of the active company; unknown code is an error |
| `discount_percent` | no | -100 to 100, at most 2 decimals; default `0`; needs a price zone |
| `payment_terms_days` | no | whole number, not negative; default `30`; needs a price zone |
| `vat_regime` | no | `domestic`, `intra_eu`, `outside_eu` or `domestic_reverse_charge`; default derived from the company's country, the customer's country and VAT number |
| `delivery_street`, `delivery_postal_code`, `delivery_city` | no | the delivery address, when it differs from the main address; empty means the same. A blank cell clears the value, a missing column keeps it |
| `delivery_country_code` | no | 2 letters, stored upper case; required as soon as any delivery column of the customer has a value |
| `blocked` | no | boolean; default `false`. A blank cell removes the block and its reason in every company. Omit the column to preserve existing holds. A blocked customer gets no new quotations or orders |
| `blocked_reason` | no | at most 500 characters; cleared when `blocked` is false |
| `website` | no | at most 200 characters; no `https://` needed |
| `mobile`, `fax` | no | at most 50 characters each |
| `peppol_id` | no | the Peppol address as `scheme:value`, for example `0208:0403170701`; check digits are verified |
| `invoice_reference` | no | reference on electronic invoices, at most 100 characters |

When importing a new export into an older version, map only the columns that version supports. An unmapped file with unknown columns is rejected. Keep the original file to retain all fields.

The customer fields are shared by all companies, so a blocked customer is blocked in every company.

```csv
code,name,vat_number,email,phone,street,postal_code,city,country_code,language,active,price_zone_code,discount_percent,payment_terms_days,vat_regime,delivery_street,delivery_postal_code,delivery_city,delivery_country_code,blocked,blocked_reason,website,mobile,fax
C0001,Acme Works,,info@acme.example,,Main Street 1,1000,Brussels,BE,en,true,STANDARD,5,30,domestic,Dock 4,6211,Maastricht,NL,false,,www.acme.example,+32 470 00 00 00,
```

## products

Key: `code`. Permission: `products.write`. The product cost (`standard_cost`) is not importable; a `standard_cost` column is rejected as unknown.

| Column | New needs value | Rules and default for a new record |
|---|---|---|
| `code` | yes (key) | |
| `name` | yes | |
| `description` | no | empty |
| `unit` | no | free text; default `pcs` |
| `product_type` | no | `purchased`, `manufactured`, `configurable` or `service`; default `purchased` |
| `vat_rate` | yes, unless `vat_category` or `vat_rate_override` is given | not negative, below 100, at most 2 decimals; when only the rate is given, the category is derived from the company country's VAT rules |
| `vat_category` | no | a VAT category of the company's country rules |
| `vat_rate_override` | no | at most 2 decimals |
| `tracking` | no | `none`, `serial` or `lot`; default `none`; a service cannot be tracked |
| `family_code` | no | code of a product family; unknown code is an error; blank clears |
| `non_discountable`, `price_on_request`, `price_is_indicative`, `active` | no | booleans; default `false`, `false`, `false`, `true` |
| `included_in_turnover` | no | boolean; blank clears |
| `reorder_min`, `reorder_max` | no | not negative, at most 4 decimals; max at least min |
| `lead_time_days` | no | whole number, not negative |
| `barcode` | no | the main barcode (the first for one stock unit; other barcodes are kept); unique across products, a GTIN (8, 12, 13 or 14 digits) needs a correct check digit (ADR 0125) |
| `packaging_category_code` | no | code of an active packaging category |
| `length_mm`, `width_mm`, `height_mm`, `weight_g` | no | whole numbers above 0 |
| `default_production_remark` | no | free text |
| `name_<language>`, `description_<language>` | no | translations, for example `name_fr`; the suffix must be an ISO 639-1 code; any number of languages |
| `attr_<key>` | no | a product attribute, for example `attr_kw`; `<key>` must be an active attribute definition of scope `product` ([[Attributes-and-Products]]); any number of them |

**Attribute columns.** A technical sheet usually has one column per specification. Each maps to one `attr_<key>` field; the attribute definition says how the cell is read:

| Kind of the definition | Cell | Example |
|---|---|---|
| number | a number (`.` or `,` as decimal mark) | `0,55` |
| range | `min..max` | `300..600` |
| boolean | `true`/`false` (also `1`/`0`, `yes`/`no`) | `yes` |
| text | text, at most 1000 characters | `IP65 housing` |
| select | one of the option values of the definition | `wall` |

The unit is the definition's. A blank cell removes the attribute from the product; attributes the file has no column for stay as they are. A column whose key has no active definition stops the import before any row is read: define the attribute first, or leave the column out. In the mapping screen every defined attribute is offered as a field (with its label and how to write it), and a file column named after the key or the label of an attribute is paired with it. The export has one `attr_<key>` column per defined attribute that at least one product has.

Translations: a name sets that language's name; a description without a name sets the description on the stored translation (or, for a new translation, uses the product's own name as its name); blank or absent cells change nothing. A translation is never deleted by an import.

```csv
code,name,description,unit,product_type,vat_rate,tracking,family_code,active,name_fr
UNIT-100,Pump unit,Centrifugal pump,pcs,purchased,21,none,,true,Unite de pompe
```

## zone_prices

Key: `product_code` + `zone` + `valid_from`. Permission: `prices.write`. One row per product, price zone and start date. All four columns are required.

| Column | Rules |
|---|---|
| `product_code` | an existing product; an unknown one is an error, or the row is skipped when you chose to skip unmatched products |
| `zone` | code of a price zone of the company |
| `valid_from` | `YYYY-MM-DD` |
| `unit_price` | at most 4 decimals; required |

A new dated price can start on any date. The price of an entry that is in effect (`valid_from` today or earlier) is history and cannot be changed (add a new date instead); a planned price can be corrected. The import never applies a zone's default multiplier or rounding. The export holds the whole history.

```csv
product_code,zone,valid_from,unit_price
UNIT-100,STANDARD,2027-01-01,12.34
```

## price_list_items

Key: `price_list` + `product_code`. Permission: `price_lists.write`. Item descriptions are not part of the file.

| Column | New needs value | Rules |
|---|---|---|
| `price_list` | yes (key) | code of a price list of the company |
| `product_code` | yes (key) | an existing product |
| `position` | yes | dotted string, see below |
| `group_title_<language>` | no | title of the deepest group in the row's path, for example `group_title_en`; any ISO 639-1 code; a title may not exceed the maximum length |
| `price_on_request`, `net`, `indicative`, `hidden` | no | booleans; a new item starts `false` |

The position `2.1.A` is read as groups and sort key: the first *N* segments are the group path (each a whole number, the sort order among siblings; missing groups are created) and the rest is the item's sort key. *N* is a **setting of the price list** (`import_group_levels`, 1 to 4, default 2), as are `import_title_conflict` (which title a group gets when its rows disagree: `lowest_position` default, `first_row`, `error`) and `import_short_position` (a position with fewer than *N* segments: `shallower_group` default, or `error`). Set them on the list before importing ([[Prices-and-Price-Lists]]). A row without a position leaves an existing item where it is; a new item needs one. Two existing sibling groups with the same sort order make a path ambiguous: fix the tree in the editor first.

```csv
price_list,product_code,position,group_title_en,price_on_request,net,indicative,hidden
PL-2027,UNIT-100,1.1,Pumps,false,false,false,false
```

## contacts

Key: `email` (the contact's primary e-mail address, compared in lower case). The key may be empty, or the column left out of the mapping, when rows are matched on `external_id` and the row has one: a person without an e-mail address is then identified by the id they have in the old system (see below). Permission: `contacts.write`.

| Column | New needs value | Rules and default |
|---|---|---|
| `email` | yes (key), unless the row is matched on an external id | a valid address; a contact that has no address gets it from the file, one that has an address keeps it (an empty cell or another address changes nothing) |
| `customer_code` | yes | an existing customer; a contact whose e-mail belongs to another customer is an error |
| `first_name` | no | |
| `last_name` | yes | |
| `job_title`, `notes` | no | blank clears |
| `title` | no | `mr`, `ms` or `none`; default `none` |
| `address_form` | no | `formal` or `informal`; default `formal` |
| `language` | no | an ISO 639-1 code; `nl_BE` is read as `nl` |
| `phone` | no | the contact's work phone; write it with the country code (`+32 ...`); blank removes it |
| `mobile` | no | the contact's mobile phone, written like `phone`; blank removes it |
| `active` | no | boolean; default `true` |

New contacts get no portal access from an import. To import people without e-mail, map `external_source` and `external_id` and match by external ID. Each distinct reference identifies one person. Repeated references follow the duplicate rule. A row with neither an address nor a matching method based on an external ID fails validation. A later import with the same reference can add an address.

**Re-importing an export.** The contact export includes every contact and omits external references. A blank `email` cell prevents the whole file from importing by e-mail. Separate those rows and verify that each original source and ID still points to the intended contact in this company before importing by external ID. A new or removed reference can create a duplicate, and a reassigned reference can update someone else. If you cannot verify the reference, leave that row out and edit the contact directly.

```csv
email,customer_code,first_name,last_name,job_title,title,address_form,language,phone,mobile,notes,active
ada@example.com,C0001,Ada,Lovelace,Buyer,ms,formal,en,+32 475 12 34 56,,,true
```

## suppliers

Key: `code`. Permission: `purchasing.write`.

| Column | New needs value | Rules and default |
|---|---|---|
| `code` | yes (key) | stored and compared in upper case |
| `name` | yes | |
| `country` | yes | 2 letters ISO code |
| `currency` | no | default `EUR` |
| `email`, `phone`, `contact_person`, `notes` | no | blank clears |
| `payment_terms_days` | no | whole number, not negative; default `30` |
| `tax_id` | no | checked when added or changed, against the country |
| `active` | no | boolean; default `true` |
| `discount_percent` | no | the discount you receive on the supplier's list prices; 0 to 100, at most 2 decimals; blank is `0` |

```csv
code,name,country,currency,email,phone,contact_person,payment_terms_days,tax_id,active,notes,discount_percent
S0001,Steel Supply,BE,EUR,sales@steel.example,,,30,,true,,12.5
```

## supplier_products

Key: `supplier_code` + `product_code`. Permission: `purchasing.write`. One row per product a supplier offers: the supplier's code and name for it and the terms of buying it. Only suppliers that have a code can be imported and exported.

| Column | New needs value | Rules and default |
|---|---|---|
| `supplier_code` | yes (key) | code of a supplier of the company |
| `product_code` | yes (key) | an existing product; an unknown one is an error, or the row is skipped when you chose to skip unmatched products |
| `product_code_type` | no | `own` (default): `product_code` is your product code. `supplier`: it is the supplier's code, see below |
| `supplier_product_code` | no | at most 100 characters; blank clears. A new row found by the supplier's code takes that code |
| `supplier_product_name` | no | at most 300 characters; blank clears |
| `currency` | no | 3 letters; default: the supplier's currency |
| `moq` | no | minimum order quantity, greater than zero, at most 4 decimals; default `1` |
| `order_multiple` | no | greater than zero; blank clears |
| `lead_time_days` | no | whole number, not negative; default `0` |
| `is_preferred` | no | boolean. `true` makes this supplier the preferred one of the product and takes the mark from the others; a file cannot name two for one product |
| `price_on_request` | no | boolean: the supplier has no list price for the product |
| `price_is_indicative` | no | boolean: the list price is a guide |
| `non_discountable` | no | boolean: the supplier's discount does not apply |
| `url` | no | the supplier's page or datasheet, an `https` address; blank clears |

**The supplier's own codes.** A supplier's file usually does not hold your product codes. Give `product_code_type` the fixed value `supplier` in the mapping and map the supplier's code column to `product_code`. The product is then the one that supplier already sells under that code, or the one that carries the code as an external reference whose source is the supplier's code (import the products first, with `external_id` mapped to the supplier's code and `external_source` fixed to the supplier's code). A code that fits no product, or more than one, is a row error.

```csv
supplier_code,product_code,supplier_product_code,supplier_product_name,moq,lead_time_days,is_preferred
S0001,UNIT-100,ST-4411,Pump unit 100,5,14,true
```

## supplier_prices

Key: `supplier_code` + `product_code` + `valid_from` + `min_quantity`. Permission: `purchasing.write`. One row per list price: from `min_quantity` units, a unit costs `unit_price` from `valid_from` on. The supplier must already offer the product (import `supplier_products` first).

| Column | Rules |
|---|---|
| `supplier_code` | code of a supplier of the company |
| `product_code`, `product_code_type` | as for `supplier_products` |
| `valid_from` | `YYYY-MM-DD`; often a fixed value of the mapping |
| `min_quantity` | greater than zero, at most 4 decimals; blank or absent: the minimum order quantity of the supplier product |
| `unit_price` | not negative, at most 4 decimals; required. In the currency of the supplier product |

The prices that share a start date are one price set. The set with the latest start date that has come applies, and it replaces the earlier set entirely: a quantity break that is not in the new set no longer exists. A new set can start on any date. A set that is or was in effect is history: a row that would change one of its prices or add a break to it is an error (add a set with a new start date instead). A set that has not started can gain breaks and have prices corrected. An import never deletes a break; delete a planned set in the app or through the API. The export holds the whole history.

A price list with a column per quantity break is loaded with one mapping per price column, each with `min_quantity` as a fixed value.

```csv
supplier_code,product_code,valid_from,min_quantity,unit_price
S0001,UNIT-100,2027-01-01,5,98.50
S0001,UNIT-100,2027-01-01,50,92.00
```

## stock_opening_balances

For products **without** tracking. Key: `product_code` + `warehouse_code` + `location_code`. Permission: `inventory.admin`. `unit_cost` is optional; the other columns are required. The import posts an opening receipt.

| Column | Rules |
|---|---|
| `product_code` | an active stock product (not a service) with tracking `none` |
| `warehouse_code`, `location_code` | an active internal location in an active warehouse |
| `quantity` | positive, at most 14 integer digits and 4 decimals |
| `unit_cost` | optional: cost per stock unit in the company currency, 0 or more, at most 4 decimals; needs `inventory.cost`. Default: the standard cost of the product. It sets the average cost (ADR 0019) |

An error if the location already holds stock of that product. A key already posted with the same quantity is unchanged; with a different quantity it is an error (use a stock adjustment), and with another cost too (a stock adjustment does not change the posted cost).

```csv
product_code,warehouse_code,location_code,quantity
UNIT-100,MAIN,A-01,25
```

## lot_opening_balances

For **lot-tracked** products. Key: `product_code` + `warehouse_code` + `location_code` + `lot_number`. Permission: `inventory.admin`. Same rules as above with a lot; the product must have tracking `lot`.

| Column | Rules |
|---|---|
| `product_code`, `warehouse_code`, `location_code`, `lot_number`, `quantity` | required, as above |
| `expiry_date` | optional, `YYYY-MM-DD`; a lot must have the same expiry date everywhere in the file, and the same date as an existing lot of that number |
| `unit_cost` | optional, as above |

```csv
product_code,warehouse_code,location_code,lot_number,expiry_date,quantity
UNIT-200,MAIN,A-02,L2026-11,2028-06-30,40
```

## serial_opening_balances

For **serial-tracked** products: one row per physical unit. Key: `product_code` + `serial_number`. Permission: `inventory.admin`. `unit_cost` is optional; the other columns are required.

| Column | Rules |
|---|---|
| `product_code` | an active stock product with tracking `serial` |
| `warehouse_code`, `location_code` | an active internal location in an active warehouse |
| `serial_number` | not already stocked or unavailable for opening stock; a serial already posted to another location is an error (use a stock transfer) |
| `unit_cost` | optional, as above |

```csv
product_code,warehouse_code,location_code,serial_number
UNIT-300,MAIN,A-03,SN-000123
```

## exchange_rates

Rates of other currencies against the company currency, one row per currency and date. Key: `currency` + `rate_date`. Permission: `inventory.admin` and `inventory.cost`. A rate holds from its date until the next rate of that currency; a receipt at a cost in another currency is converted at the rate of its date (ADR 0019). A row for a date that has a rate replaces it.

| Column | Rules |
|---|---|
| `currency` | three letters, not the company currency |
| `rate_date` | `YYYY-MM-DD` |
| `rate` | units of the company currency for one unit of `currency`; more than 0, at most 8 decimals |

```csv
currency,rate_date,rate
USD,2027-01-04,0.9612
```

## open_sales_orders

One row per remaining order line. Key: `source_order_number` + `line_number`. Permission: `orders.write`. The importer assigns the TradoCraft order number and creates a confirmed revision 1 with a snapshot of the customer. The source number is searchable in Sales.

| Column | New needs value | Rules |
|---|---|---|
| `source_order_number` | yes (key) | one number per order |
| `line_number` | yes (key) | positive whole number, unique within the order |
| `customer_code` | yes | an active customer that is not blocked |
| `order_date` | yes | `YYYY-MM-DD` |
| `currency` | yes | three letters |
| `customer_reference` | no | |
| `vat_regime` | no | `domestic` (default), `domestic_reverse_charge`, `intra_eu` or `outside_eu` |
| `product_code` | yes | an active product |
| `quantity` | yes | the outstanding quantity; positive, at most 4 decimals, in the product's current unit |
| `unit_price` | yes | net, before VAT, at most 4 decimals |
| `vat_rate` | yes | 0 to 100, at most 2 decimals; must be 0 for any regime other than `domestic` |

Repeat the order's header values on every line; differing values within one order are an error. Supply all lines of an order in one file. An order that was imported before can only be repeated identically; a changed or added line is an error (correct it in Sales). The report counts source lines.

```csv
source_order_number,line_number,customer_code,order_date,currency,customer_reference,vat_regime,product_code,quantity,unit_price,vat_rate
LEGACY-17,1,C0001,2026-12-01,EUR,PO-42,domestic,UNIT-100,2,12.34,21
LEGACY-17,2,C0001,2026-12-01,EUR,PO-42,domestic,UNIT-200,1,6.32,21
```

## open_quotations

One row per quotation line. Key: `source_quotation_number` + `line_number`. Permission: `quotations.write`. The importer assigns a TradoCraft number and stores revision 1. Nothing is sent by mail.

| Column | New needs value | Rules |
|---|---|---|
| `source_quotation_number` | yes (key) | |
| `line_number` | yes (key) | positive whole number |
| `customer_code` | yes | an active customer that is not blocked and has commercial terms for the importing company |
| `quote_date`, `valid_until` | yes | `YYYY-MM-DD`; validity must end on or after the quotation date |
| `status` | yes | `draft` (editable) or `sent` (already issued; eligible for acceptance and conversion) |
| `currency` | yes | three letters |
| `vat_regime` | no | as for orders; default `domestic` |
| `notes` | no | |
| `product_code` | yes | an active product |
| `quantity` | yes | positive, at most 4 decimals |
| `unit_price` | yes | net, before VAT, at most 4 decimals |
| `vat_rate` | yes | as for orders |

Repeat the header values on every line. Same retry rules as orders: identical is unchanged, changed or additional lines are an error.

```csv
source_quotation_number,line_number,customer_code,quote_date,valid_until,status,currency,vat_regime,notes,product_code,quantity,unit_price,vat_rate
LEGACY-Q17,1,C0001,2026-12-01,2027-01-15,sent,EUR,domestic,,UNIT-100,2,12.34,21
LEGACY-Q17,2,C0001,2026-12-01,2027-01-15,sent,EUR,domestic,,UNIT-200,1,6.32,21
```

## open_helpdesk_tickets

One row per case. Key: `source_ticket_number`. Permission: `helpdesk.write`. Import skips creation rules, mails and SLA scheduling; imported tickets use cutover timestamps. The body becomes an internal note. The company's default team is used when configured.

| Column | New needs value | Rules and default |
|---|---|---|
| `source_ticket_number` | yes (key) | unique within the company |
| `subject` | yes | |
| `status` | yes | `new`, `open`, `pending_customer` or `pending_internal` (not `closed`) |
| `priority` | yes | `low`, `normal`, `high` or `urgent` |
| `customer_code` | no | for a new ticket an active customer |
| `category` | no | `question` (default), `lead`, `quote_change`, `order_confirmation`, `production_question`, `service`, `complaint` or `other` |
| `contact_name` | no | |
| `contact_email` | no | a valid address |
| `language` | no | an ISO 639-1 code (`nl_BE` is read as `nl`); default the customer's language, else the company's |
| `body` | no | |

Repeating the original row leaves the ticket unchanged even after agents edited it; a changed row is an error.

```csv
source_ticket_number,subject,status,priority,customer_code,category,contact_name,contact_email,language,body
LEGACY-T17,Pump stops after startup,pending_customer,high,C0001,service,Ada,ada@example.com,en,Awaiting diagnostic readings.
```

## budget_lines

One row per budget, account and combination of analytic accounts. Key: `fiscal_year` + `budget` + `account` + `analytics`. Permission: `accounting.write`. The budget exists already and is a draft ([[Budgets]]). A row replaces the amounts of a line that is there; lines that are not in the file stay.

| Column | New needs value | Rules |
|---|---|---|
| `fiscal_year` | yes (key) | the name of the fiscal year, such as `2027` |
| `budget` | yes (key) | the name of the budget |
| `account` | yes (key) | the code of an income or expense account |
| `analytics` | no (key) | `dimension=code`, with a vertical bar between two; put a backslash before a vertical bar, an equals sign or a backslash that is part of a code: `cost_centre=C1\|project=P1`, in any order |
| `notes` | no | at most 2000 characters |
| `year_amount` | one of the two | spread evenly over the periods; at most 2 decimals. A line that already has this total keeps its amounts per period: give the periods to divide it in another way |
| `period_1` to `period_24` | one of the two | the amount per period of the year; an empty one is zero. With `year_amount` as well, they have to add up to it |

Amounts are positive for a revenue on an income account and for a cost on an expense account. The file has `year_amount` or `period_1`, or both.

```csv
fiscal_year,budget,account,analytics,year_amount
2027,First,4000,,120000
2027,First,6000,cost_centre=C1|project=P1,2400
```

Related: [[Importing-Data]], [[Troubleshooting]].
