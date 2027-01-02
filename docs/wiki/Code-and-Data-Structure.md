# Code and data structure

How the Rust code is divided, and which tables sit behind a sale. For the running programs, see [[Architecture]].

## The crates

TradoCraft is a modular monolith: each module is a Rust crate in `crates/`, and the programs in `apps/` put them
together. An arrow means "depends on". The number is how many crates a group has.

![Dependency diagram: the staff API mounts all domain crates; imports and the portal use the commercial, supply and service crates; all groups use the shared crates](images/crates.svg)

| Group | Crates |
|---|---|
| Commercial | `crm`, `products`, `pricing`, `sales`, `configurator` |
| Supply and finance | `engineering`, `inventory`, `purchasing`, `production`, `mrp`, `delivery`, `finance`, `bankfiles` |
| Service | `helpdesk`, `repairs`, `fieldservice`, `planning`, `calendar`, `kb` |
| Reports and to-dos | `reports`, `todo` |
| Imports and portal | `imports`, `portal` |
| Shared | `core`, `documents`, `chatter`, `accounting`, `einvoice` |
| Web client | `web-ui`, `api-client` |

- **`core` holds what every module needs:** sign-in, rights, companies, the audit trail, files and the mail queue.
- **Commercial and supply point at each other as groups, not as crates.** For example, `sales` uses `inventory`, and
  `delivery` uses `sales`. Cargo does not allow two crates to depend on each other.
- **`pricing`, `einvoice` and `bankfiles` use no other TradoCraft crate.** They calculate or read files, without a
  database.
- **The web client only speaks HTTP.** `web-ui` uses `api-client` and no server crate. `api-client` is written by
  hand, and CI compares it with the API description in `api/openapi.json`. The Flutter app in `app/` has a client that
  is generated from that same file.

## The core tables of a sale

There is one database, with one PostgreSQL schema per module. This picture shows only the key columns.

![Entity relationship diagram: customers, products, quotations, orders, order lines, delivery notes and lines, customer documents, journal entries and lines, and stock moves, with their foreign keys](images/data-model.svg)

- **Customers and products are shared by all companies.** Every company has its own rows in the other
  tables. Those have a `company_id` that refers to `core.companies` (those lines are not drawn); the lines of an order
  and of a delivery note follow the order or note they belong to. What a company agreed with
  a customer, such as the price zone and the rebate, is kept per company.
- **Each revision of a quotation is its own row.** A quotation leads to at most one order. Only imported orders have no
  quotation.
- **Invoices and credit notes share one table,** `finance.customer_documents`; `kind` tells them apart.
- **Stock moves cannot be changed or deleted.** The database refuses it. A mistake is reversed with a new move.
- **Some links have no foreign key.** A journal entry names its invoice or delivery note in `source_type` and
  `source_id`, and a stock move names its document in `reference_type` and `reference_id`. The database does not check
  these.
- **Left out:** quotation lines, order revisions, invoice lines, and the bank and reconciliation tables.
