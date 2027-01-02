# tradocraft

An integrated business platform for a manufacturing and service company:
CRM, quotations, products, inventory, production, repairs, field service, helpdesk and invoicing,
built to progressively replace a CRM and an external accounting package. Inspired by the breadth of open-source ERPs, built around
our own processes.

**Stack:** Rust (Axum, SQLx) · PostgreSQL · Flutter (Windows, Android, iOS, web) · Typst for PDFs.

> **Status: pre-1.0 (v0.9.0 is the latest release).** Interfaces, configuration and database schema may
> still change in a minor release; see the [CHANGELOG](CHANGELOG.md) and the [versioning policy](docs/RELEASING.md).
> Modules that exist: CRM (customers, contacts, opportunities), products with price zones, rebates and
> price lists, quotations and sales orders, customer invoices, stock, purchasing and delivery, production
> with work centres, material requirements planning and planning boards, bills of materials with serial
> numbers, helpdesk, knowledge base and customer portal, field service with an offline technician
> queue, a shared calendar, a double-entry accounting ledger, reports, data import and an audit log. Clients: a Flutter app (Windows, Android, iOS, web) and a
> Leptos web frontend at `/app/` that so far covers only some workflows (see the roadmap).
> The accounting ledger is exported to an external accounting package by default, or
> kept as the statutory book of record per company ([ADR 0123](docs/adr/0123-accounting-ledger.md)).
> Staff MFA uses the identity provider and supports
> [per-role enforcement](docs/runbooks/identity-provider-setup.md#staff-multi-factor-authentication).
> First-release work includes several security findings, a signed Android build and real-world testing of some features
> (see "First release checklist" in the [ROADMAP](docs/ROADMAP.md)). The packaged Docker and Windows
> demo setups are for local evaluation only (development sign-in); do not expose them to a network.
> Architecture and plans: [ARCHITECTURE](docs/ARCHITECTURE.md), [ROADMAP](docs/ROADMAP.md).


https://github.com/user-attachments/assets/5c0a13d6-0781-4483-b2d3-06a2690ea5f5

### Introduction and tutorial videos

[Explore the interactive tutorial database visualizer](https://tradocraft.github.io/TradoCraft/tutorial-db-visualizer.html) to follow each chapter from the Flutter interface through the Rust API to PostgreSQL.

Short walkthroughs recorded from the real app in a tutorial environment. The voiceover is AI-generated.
Click a picture to play the video. ([All releases](https://github.com/TradoCraft/TradoCraft/releases))

**Introduction and tutorial, part one** (2 min 9 s): what TradoCraft is, the welcome chapter, the keyboard shortcut badges
(hold Alt or Ctrl) and building a conveyor belt assembly with its motors, drive, assembly drawing and bill of materials.

[![TradoCraft introduction and tutorial part one](docs/media/intro-tutorial-part-1.jpg)](https://github.com/TradoCraft/TradoCraft/releases/download/video-intro-tutorial-part-1/tradocraft-introduction-and-tutorial-part-one.mp4)

**Tutorial, part two: PLCs and licences** (1 min 13 s): a standard PLC with 10 outputs, licences for 30, 50 and 100 outputs,
an RS-485 expansion module and a master network controller, and the narrator's "Do this step for me".

[![TradoCraft tutorial part two: PLCs and licences](docs/media/tutorial-part-2-plcs.jpg)](https://github.com/TradoCraft/TradoCraft/releases/download/video-tutorial-part-2-plcs/tradocraft-tutorial-part-two-plcs.mp4)

**Tutorial, part three: the operator display** (51 s): the RS-485 operator display with its I2C swipe card reader and
temperature sensor, and the chapter map.

[![TradoCraft tutorial part three: the operator display](docs/media/tutorial-part-3-displays.jpg)](https://github.com/TradoCraft/TradoCraft/releases/download/video-tutorial-part-3-displays/tradocraft-tutorial-part-three-the-operator-display.mp4)

**Tutorial, part four: sensors and actuators** (46 s): an infrared sensor, a 4-20 mA analog sensor, a solenoid pusher and a
label stamper switched by a PowerFET, and Ctrl+F to search a list.

[![TradoCraft tutorial part four: sensors and actuators](docs/media/tutorial-part-4-sensors.jpg)](https://github.com/TradoCraft/TradoCraft/releases/download/video-tutorial-part-4-sensors/tradocraft-tutorial-part-four-sensors-and-actuators.mp4)

**Tutorial, part five: suppliers** (1 min 17 s): two suppliers and their price lists, with unit price, lead time and minimum
order quantity.

[![TradoCraft tutorial part five: suppliers](docs/media/tutorial-part-5-suppliers.jpg)](https://github.com/TradoCraft/TradoCraft/releases/download/video-tutorial-part-5-suppliers/tradocraft-tutorial-part-five-suppliers.mp4)

**Tutorial, part six: buying and receiving** (1 min 43 s): a purchase order, approved and sent, a new warehouse, two goods
receipts and the stock.

[![TradoCraft tutorial part six: buying and receiving](docs/media/tutorial-part-6-buying.jpg)](https://github.com/TradoCraft/TradoCraft/releases/download/video-tutorial-part-6-buying/tradocraft-tutorial-part-six-buying-and-receiving.mp4)

**Tutorial, part seven: checking the invoices** (1 min 19 s): a supplier invoice registered from the purchase order, the
three-way match, approving, disputing a suspicious invoice, the tolerances and where the payment status comes from.

[![TradoCraft tutorial part seven: checking the invoices](docs/media/tutorial-part-7-invoices.jpg)](docs/media/tradocraft-tutorial-part-seven-checking-the-invoices.mp4)

**Tutorial, part eight: building the conveyors** (1 min 18 s): a production division, a production order for five
conveyors, starting and completing it, and the stock afterwards.

[![TradoCraft tutorial part eight: building the conveyors](docs/media/tutorial-part-8-manufacturing.jpg)](https://github.com/TradoCraft/TradoCraft/releases/download/video-tutorial-part-8-manufacturing/tradocraft-tutorial-part-eight-building-the-conveyors.mp4)

**Tutorial, part nine: prices and zones** (1 min 2 s): a new price zone, and a price for the conveyor in that zone and in
an existing one.

[![TradoCraft tutorial part nine: prices and zones](docs/media/tutorial-part-9-prices.jpg)](docs/media/tradocraft-tutorial-part-nine-prices-and-zones.mp4)

**Tutorial, part ten: a new customer writes in** (1 min 6 s): an e-mail becomes a
ticket, and the ticket becomes a customer.

[![TradoCraft tutorial part ten: a new customer writes in](docs/media/tutorial-part-10-customer.jpg)](docs/media/tradocraft-tutorial-part-ten-a-new-customer-writes-in.mp4)

**Tutorial, part eleven: the quotation** (55 s): a quotation at the customer's zone price, with a
delivery time, marked as sent.

[![TradoCraft tutorial part eleven: the quotation](docs/media/tutorial-part-11-quotation.jpg)](docs/media/tradocraft-tutorial-part-eleven-the-quotation.mp4)

**Tutorial, part twelve: change, order, production** (1 min 7 s): the customer wants ten instead of eight:
a new revision, a sales order, and production for the order and for stock.

[![TradoCraft tutorial part twelve: change, order, production](docs/media/tutorial-part-12-change.jpg)](docs/media/tradocraft-tutorial-part-twelve-change-order-production.mp4)

**Tutorial, part thirteen: working a ticket** (51 s): an internal note, a tag, time spent, an
escalation and the prepared answers.

[![TradoCraft tutorial part thirteen: working a ticket](docs/media/tutorial-part-13-helpdesk.jpg)](docs/media/tradocraft-tutorial-part-thirteen-working-a-ticket.mp4)

**Tutorial, part fourteen: custom product properties** (1 min 1 s): define your own
product properties, and record them on a product.

[![TradoCraft tutorial part fourteen: custom product properties](docs/media/tutorial-part-14-attributes.jpg)](docs/media/tradocraft-tutorial-part-fourteen-custom-product-properties.mp4)

**Tutorial, part fifteen: delivering and invoicing** (1:03): reserve the conveyors, ship them to the customer, and invoice what was shipped.

[![TradoCraft tutorial part fifteen: delivering and invoicing](docs/media/tutorial-part-15-delivering.jpg)](docs/media/tradocraft-tutorial-part-fifteen-delivering-and-invoicing.mp4)

**Tutorial, part sixteen: starting the books** (0:58): set up the accounts, switch on automatic posting, and read the entry of an invoice.

[![TradoCraft tutorial part sixteen: starting the books](docs/media/tutorial-part-16-books.jpg)](docs/media/tradocraft-tutorial-part-sixteen-starting-the-books.mp4)

**Tutorial, part seventeen: getting paid** (0:51): import a bank statement, confirm the match, and see the invoice turn to paid.

[![TradoCraft tutorial part seventeen: getting paid](docs/media/tutorial-part-17-bank.jpg)](docs/media/tradocraft-tutorial-part-seventeen-getting-paid.mp4)

**Tutorial, part eighteen: paying suppliers** (1:15): have a supplier's bank account checked, and prepare and approve a payment run.

[![TradoCraft tutorial part eighteen: paying suppliers](docs/media/tutorial-part-18-paying.jpg)](docs/media/tradocraft-tutorial-part-eighteen-paying-suppliers.mp4)

**Tutorial, part nineteen: reading the figures** (1:06): read the profit and loss, the balance sheet, the cash flow and what you still owe.

[![TradoCraft tutorial part nineteen: reading the figures](docs/media/tutorial-part-19-figures.jpg)](docs/media/tradocraft-tutorial-part-nineteen-reading-the-figures.mp4)

**Tutorial, part twenty: barcodes and counting** (0:48): give a product a barcode, and count your stock with a scanner.

[![TradoCraft tutorial part twenty: barcodes and counting](docs/media/tutorial-part-20-counting.jpg)](docs/media/tradocraft-tutorial-part-twenty-barcodes-and-counting.mp4)

**Tutorial, part twenty-one: picking, packing and shipping** (1:10): fetch the goods of two orders in one walk, pack them and ship them.

[![TradoCraft tutorial part twenty-one: picking, packing and shipping](docs/media/tutorial-part-21-picking.jpg)](docs/media/tradocraft-tutorial-part-twenty-one-picking-packing-and-shipping.mp4)

**Tutorial, part twenty-two: the calendar** (1:04): plan a meeting from a ticket, at a time that suits everybody, with a room.

[![TradoCraft tutorial part twenty-two: the calendar](docs/media/tutorial-part-22-calendar.jpg)](docs/media/tradocraft-tutorial-part-twenty-two-the-calendar.mp4)

**Tutorial, part twenty-three: buying at the right price** (1:01): record supplier prices per quantity and from a date, and order at the price that applies.

[![TradoCraft tutorial part twenty-three: buying at the right price](docs/media/tutorial-part-23-offers.jpg)](docs/media/tradocraft-tutorial-part-twenty-three-buying-at-the-right-price.mp4)

**Tutorial, part twenty-four: a machine of your own** (1:23): make a fixed asset of a machine you bought, and spread its price over the months.

[![TradoCraft tutorial part twenty-four: a machine of your own](docs/media/tutorial-part-24-machine.jpg)](docs/media/tradocraft-tutorial-part-twenty-four-a-machine-of-your-own.mp4)

**Tutorial, part twenty-five: a plan for the money** (1:31): make a budget with a cost centre, see an order go over it, and change the plan.

[![TradoCraft tutorial part twenty-five: a plan for the money](docs/media/tutorial-part-25-budget.jpg)](docs/media/tradocraft-tutorial-part-twenty-five-a-plan-for-the-money.mp4)

**Tutorial, part twenty-six: what do we need?** (1:24): a big order comes in, and the planning says what to build, what to buy and what must come sooner.

[![TradoCraft tutorial part twenty-six: what do we need?](docs/media/tutorial-part-26-planning.jpg)](docs/media/tradocraft-tutorial-part-twenty-six-what-do-we-need.mp4)

**Tutorial, part twenty-seven: a conveyor comes back** (1:14): take in a parcel, match it with the repair the customer announced, send it to the workshop, write down what was wrong, and ship it back.

[![TradoCraft tutorial part twenty-seven: a conveyor comes back](docs/media/tutorial-part-27-repairs.jpg)](docs/media/tradocraft-tutorial-part-twenty-seven-a-conveyor-comes-back.mp4)

**Tutorial, part twenty-eight: Tom goes to Brightwheel** (1:10): plan a job at the customer, tick the tasks, write down the time and the parts, let the customer sign, and get the report.

[![TradoCraft tutorial part twenty-eight: Tom goes to Brightwheel](docs/media/tutorial-part-28-service.jpg)](docs/media/tradocraft-tutorial-part-twenty-eight-tom-goes-to-brightwheel.mp4)

**Tutorial, part twenty-nine: saying sorry with a credit note** (0:55): open a paid invoice, give 200 euros back with a credit note, and see that you now owe the customer.

[![TradoCraft tutorial part twenty-nine: saying sorry with a credit note](docs/media/tutorial-part-29-credit.jpg)](docs/media/tradocraft-tutorial-part-twenty-nine-saying-sorry-with-a-credit-note.mp4)

**Tutorial, part thirty: what do we owe the taxman?** (1:07): choose the month, see the Belgian VAT return that your invoices filled in, and open the client listing.

[![TradoCraft tutorial part thirty: what do we owe the taxman?](docs/media/tutorial-part-30-vat.jpg)](docs/media/tradocraft-tutorial-part-thirty-what-do-we-owe-the-taxman.mp4)

**Tutorial, part thirty-one: how did the year go?** (0:53): add the next fiscal year, make TradoCraft the official ledger, and see the profit before you close the year.

[![TradoCraft tutorial part thirty-one: how did the year go?](docs/media/tutorial-part-31-year-end.jpg)](docs/media/tradocraft-tutorial-part-thirty-one-how-did-the-year-go.mp4)

**Tutorial, part thirty-two: what did it really cost?** (1:28): spread the bill for the transport over the goods it brought, and see in the stock value what a motor really costs.

[![TradoCraft tutorial part thirty-two: what did it really cost?](docs/media/tutorial-part-32-landed.jpg)](docs/media/tradocraft-tutorial-part-thirty-two-what-did-it-really-cost.mp4)

**Tutorial, part thirty-three: where do the goods go?** (1:19): make a receiving location and a rack, let a rule say where the motors go, and put them away by scanning.

[![TradoCraft tutorial part thirty-three: where do the goods go?](docs/media/tutorial-part-33-put-away.jpg)](docs/media/tradocraft-tutorial-part-thirty-three-where-do-the-goods-go.mp4)

**Tutorial, part thirty-four: the shelf is almost empty** (1:06): make a small picking location close to production, say how many motors belong there, and fill it from the rack by scanning.

[![TradoCraft tutorial part thirty-four: the shelf is almost empty](docs/media/tutorial-part-34-replenish.jpg)](docs/media/tradocraft-tutorial-part-thirty-four-the-shelf-is-almost-empty.mp4)

**Tutorial, part thirty-five: on its way** (1:05): send six motors to the other warehouse, see them on their way, and receive them there in two parts.

[![TradoCraft tutorial part thirty-five: on its way](docs/media/tutorial-part-35-transfer.jpg)](docs/media/tradocraft-tutorial-part-thirty-five-on-its-way.mp4)

**Tutorial, part thirty-six: count a little every day** (1:11): planned counts with classes A, B and C, a wrong number that is counted a second time, and how accurate the stock is.

[![TradoCraft tutorial part thirty-six: count a little every day](docs/media/tutorial-part-36-cycle.jpg)](docs/media/tradocraft-tutorial-part-thirty-six-count-a-little-every-day.mp4)

**Tutorial, part thirty-seven: call back a bad lot** (1:07): block a lot that turns out to be bad, trace it to the customers who have it, and reach every one of them, by phone and by mail.

[![TradoCraft tutorial part thirty-seven: call back a bad lot](docs/media/tutorial-part-37-recall.jpg)](docs/media/tradocraft-tutorial-part-thirty-seven-call-back-a-bad-lot.mp4)

**Tutorial, part thirty-eight: look ahead** (1:16): plan for what you expect to sell, around the week in which a supplier is closed, and let the planning run by itself.

[![TradoCraft tutorial part thirty-eight: look ahead](docs/media/tutorial-part-38-ahead.jpg)](docs/media/tradocraft-tutorial-part-thirty-eight-look-ahead.mp4)

**Tutorial, part thirty-nine: benches and work steps** (1:22): say on which bench and in which steps a conveyor is built, and see what that work costs, planned and real.

[![TradoCraft tutorial part thirty-nine: benches and work steps](docs/media/tutorial-part-39-benches.jpg)](docs/media/tradocraft-tutorial-part-thirty-nine-benches-and-work-steps.mp4)

**Tutorial, part forty: a full bench** (1:14): one bench gets more work than fits in a day. Find a free slot on the other one, and decide what is done first.

[![TradoCraft tutorial part forty: a full bench](docs/media/tutorial-part-40-full-bench.jpg)](docs/media/tradocraft-tutorial-part-forty-a-full-bench.mp4)

**Tutorial, part forty-one: will they buy?** (1:27): follow a possible sale on the board, from the first idea to a call, a quotation and a yes, and write down why another one was lost.

[![TradoCraft tutorial part forty-one: will they buy?](docs/media/tutorial-part-41-chances.jpg)](docs/media/tradocraft-tutorial-part-forty-one-will-they-buy.mp4)

**Tutorial, part forty-two: who buys the most?** (1:16): ask your own question: a report on your orders, with a chart, a PDF for the meeting, and a mail every Monday.

[![TradoCraft tutorial part forty-two: who buys the most?](docs/media/tutorial-part-42-report.jpg)](docs/media/tradocraft-tutorial-part-forty-two-who-buys-the-most.mp4)

**Tutorial, part forty-three: first things first** (1:05): let the helpdesk sort its own mail: a rule that puts the urgent mail on top, adds a tag and tells the customer that you are on it.

[![TradoCraft tutorial part forty-three: first things first](docs/media/tutorial-part-43-urgent.jpg)](docs/media/tradocraft-tutorial-part-forty-three-first-things-first.mp4)

**Tutorial, part forty-four: write it once** (1:06): one help article answers two customers, each in their own language: write it, publish it, and the helpdesk suggests it with the next question.

[![TradoCraft tutorial part forty-four: write it once](docs/media/tutorial-part-44-once.jpg)](docs/media/tradocraft-tutorial-part-forty-four-write-it-once.mp4)

**Tutorial, part forty-five: who still has to pay?** (1:10): see which customers are late, mail them a statement in their own language, and book the part they pay.

[![TradoCraft tutorial part forty-five: who still has to pay?](docs/media/tutorial-part-45-late.jpg)](docs/media/tradocraft-tutorial-part-forty-five-who-still-has-to-pay.mp4)

## Repository layout

```
apps/api/            HTTP server: wires modules, OpenAPI, migrations, integration tests
crates/core/         errors, auth (OIDC / dev), companies, numbering, audit trail and its viewer, VAT validation and VIES lookup, accent-insensitive search
crates/pricing/      pure pricing engine (no I/O): zone prices, discounts, rounding, VAT
crates/einvoice/     electronic invoices as Peppol UBL: checks and XML (no I/O)
crates/crm/          customers, contacts (people), per-company commercial terms, opportunities
crates/products/     products, price zones, price history
crates/sales/        quotations: drafts, snapshots, revisions, PDF data
crates/engineering/  BOM revisions, explosion, serial units and genealogy
crates/helpdesk/     tickets from e-mail and phone, threading, prepared answers, outbox, IMAP
crates/portal/       customer portal: passwordless login for contacts, their tickets, repairs and profile
crates/repairs/      repairs customers send in, workshop departments, routing workflow, photos
crates/fieldservice/ jobs at customer sites for technicians: tasks, work logs, photos
apps/worker/         background worker: IMAP polling, sending the e-mail outbox, heartbeat
apps/portal-api/     customer-facing HTTP server: only the portal, public knowledge base and survey routes
crates/documents/    Typst PDF rendering, Belgian number formatting
migrations/          SQLx migrations (one PostgreSQL schema per module)
templates/           Typst document templates (nl / fr / en)
seed/                development seed data (fictitious)
api/openapi.json     generated API contract (source of the Dart client)
app/                 Flutter application
docs/                architecture and decision records
```

## Running a packaged release

**Portable Windows x64 demo.** Download the demo ZIP from [Releases](https://github.com/TradoCraft/TradoCraft/releases), extract it, and run **Start TradoCraft Demo.exe**. The demo setup EXE installs the same bundle for the current user and adds Start menu shortcuts. Both include PostgreSQL and Typst and run offline using fictitious tutorial data. See [the demo instructions](deploy/windows/README.txt) for data, logs, and reset.

**Docker release.** On Windows, start Docker Desktop in Linux container mode. Download `docker-compose.yml` from
the [release](https://github.com/TradoCraft/TradoCraft/releases) into a folder and run:

```bash
echo "POSTGRES_PASSWORD=$(openssl rand -hex 16)" > .env   # there is no default password
docker compose up -d
```

(On Windows PowerShell set `$env:POSTGRES_PASSWORD` to a value of letters and digits instead.)

- **Web UI** — open http://localhost:8088 and use the local tutorial sign-in.
- **Windows app** — download and extract `tradocraft-windows-x64.zip`, open
  `tradocraft_app.exe`, and connect to http://localhost:8080.

Both use the same local backend and database. Compose pulls the prebuilt images and starts
PostgreSQL automatically. The backend image includes Typst. The packaged setup is for local
evaluation and uses development sign-in with loopback-bound ports.

## Running locally

Prerequisites: Rust (stable), PostgreSQL 16, [Typst](https://typst.app) CLI, Flutter SDK.

```bash
cp .env.example .env    # set POSTGRES_PASSWORD (there is no default)
docker compose up --build
```

or without Docker, against a local PostgreSQL:

```bash
cp .env.example .env    # adjust DATABASE_URL (use your own database password)
set -a; source .env; set +a
cargo run -p tradocraft-api
```

The API listens on `http://localhost:8080`; interactive API docs are at `/docs`.
With `SEED_DEV_DATA=true` a demo company is created with users `admin@example.com`,
`sales@example.com`, `manager@example.com` (sales manager), `support@example.com`,
`production@example.com`, `viewer@example.com` and `integration@example.com` (a service account
that imports configured quotations and can read customers, products and all quotations of the
company, but cannot edit or send them by hand) (development authentication only). The seed also loads a
demo configurator, a fictitious conveyor line
(`seed/configurators/conveyor_line.json`, [ADR 0034](docs/adr/0034-configurators.md)). `EXTRA_SEED_DIR`
adds your own `*.sql` demo data after the seed, and `TEMPLATE_DIR` points at your own Typst
document templates (see `.env.example`). The seed runs only once, on an empty database, so set
`EXTRA_SEED_DIR` before that first start; setting it later and restarting does not run the files.
`docker-compose.yml` does not pass `EXTRA_SEED_DIR` to the API: to use it with Docker Compose, add
it to the `api` service's `environment` and mount the directory into the container (a `volumes`
entry), or use the setup without Docker.

Environments ([ADR 0043](docs/adr/0043-environments.md)). Each environment is its own database
and its own API instance. `APP_ENV_KIND` (`live`, the default, `test` or `tutorial`; anything
else stops the API at start-up) and `APP_ENV_NAME` (default: the database name) say which one
this is. `GET /api/v1/meta/environment` returns `{name, kind, db_name, version}` without signing
in (never the host, user or password). The app keeps a list of environments, switches between
them from the account menu or the login page, and always shows the active one in a strip: yellow
for test, green for tutorial. A live environment has no strip; it is blue in the Environments list.

Test environments. `scripts/envctl clone <database> <name> [--anonymize]` copies a database
(`pg_dump | pg_restore`), clears credentials and starts a separate API instance with
`APP_ENV_KIND=test`; outside `live` the API and worker force `MAIL_TRANSPORT=files` and do not poll
IMAP unless `ALLOW_INBOUND_MAIL_IN_NON_LIVE=1`
([ADR 0048](docs/adr/0048-environment-clones-and-outbound-safety.md),
[runbook](docs/runbooks/test-environments.md)).

VAT numbers and the audit trail. Customer and supplier VAT numbers are checked as you type (format and
check digits for EU numbers; the form warns about a number another record already has), and a lookup
button asks the EU's VIES service for the name and address. `VIES_URL` changes the service or, as `off`,
switches it off (it is always off in test and tutorial environments); only the VAT number is sent
([ADR 0058](docs/adr/0058-vat-number-validation-and-lookup.md)).
Administrators see the audit trail under Administration > Audit trail, and a History button on a customer
or supplier shows that record's changes ([ADR 0059](docs/adr/0059-audit-trail-viewer.md)). Searches in the
customer, contact, supplier and product lists ignore accents and case
([ADR 0057](docs/adr/0057-accent-insensitive-search.md)).

Backups. `scripts/backupctl backup` takes a physical backup of the whole PostgreSQL server
(attachments included) and keeps 7 daily, 4 weekly and 6 monthly ones; `scripts/backupctl verify`
restores the latest into a throwaway server and checks it
([ADR 0056](docs/adr/0056-backup-and-restore.md),
[runbook](docs/runbooks/backup-and-restore.md)).

Story-mission tutorial. `scripts/tutorial-env up` creates a clean, throwaway environment of kind
`tutorial` with the demo data and prints its address; add that address in the app (login page >
Environments), sign in as `admin@example.com` and start it from the account menu > Tutorial.
`scripts/tutorial-env reset` replays it from chapter 0
([runbook](docs/runbooks/test-environments.md#do-the-tutorial-in-three-commands)).

Worker (helpdesk e-mail). By default outgoing mail is written to `./outbox` as `.eml` files;
set `MAIL_TRANSPORT=smtp` and `SMTP_*`, and `IMAP_*` to fetch incoming mail (see `.env.example`).
For several mailboxes, or a Microsoft 365 mailbox (Exchange Online, through Microsoft Graph), add
them in the app under Helpdesk > Settings > Mailboxes and give the worker each secret as
`MAILBOX_SECRET_<NAME>` ([ADR 0054](docs/adr/0054-helpdesk-mailboxes.md),
[runbook](docs/runbooks/helpdesk-mailboxes.md)):

```bash
cargo run -p tradocraft-worker
```

Flutter app (in Dutch, French, English, German or Spanish; choose in the account menu):

```bash
cd app
flutter run -d windows     # or: -d chrome, -d <android device>
```

Sign in with server `http://localhost:8080` and a development user e-mail.

Several windows at once (for instance an admin and a sales user): start each as a named
profile. A profile has its own sign-in, language, offline queue and open tabs, stored in a file
of its own (`<app support dir>/profiles/<name>.json`), and its name and roles show in the window
title and in the navigation. Without a profile the app behaves as before.

```bash
scripts/run-profile.sh admin
scripts/run-profile.sh sales      # in a second terminal
# or by hand: flutter run -d linux --dart-entrypoint-args=--profile=sales
#             TRAYD_PROFILE=sales ./tradocraft_app
```

Detail screens (tickets, quotations, orders, repairs, jobs, products, opportunities, stock, KB
articles) open in tabs above the work area: a tab keeps its screen (unsent reply, half-edited
quote) while you work in another one. Middle-click or ctrl-click a list row to open it in the
background, right-click or long-press for "open in new tab", middle-click a tab to close it. Open
tabs are restored on restart, per profile. See [ADR 0041](docs/adr/0041-workspace-tabs.md).

Customer portal (a separate web build; the demo data has portal users such as
`jan.peeters@alpha.example`). The login link is e-mailed by the worker, so with
`MAIL_TRANSPORT=files` open the newest `.eml` in `./outbox`. The company needs a `portal_url`
(the demo company has one):

```bash
cd app
flutter run -d chrome --web-port 8081 -t lib/portal/portal_main.dart \
  --dart-define=PORTAL_API_URL=http://localhost:8080 \
  --dart-define=PORTAL_COMPANY_ID=00000000-0000-7000-8000-000000000001
```

Putting the portal on the internet ([ADR 0050](docs/adr/0050-portal-surface.md),
[runbook](docs/runbooks/customer-portal.md)). Do not publish the API for it. Customers talk to a
second, small server built from the same code, `tradocraft-portal-api`, which has the portal,
public knowledge base and survey routes and nothing else: no staff routes, no `/docs`, no setup
wizard. It limits requests per client address, answers only the portal's own browser origin and
has its own small database pool. The API stays on the internal network. Locally it listens on
`http://localhost:8090` (`docker compose up` starts it too); point the portal build at it with
`--dart-define=PORTAL_API_URL=http://localhost:8090`:

```bash
cargo run -p tradocraft-portal-api    # after the API has started once (it migrates the database)
```

The API itself answers browsers only from `CORS_ALLOWED_ORIGINS` (pages served from this machine,
`localhost` or `127.0.0.1` on any port, with `AUTH_MODE=dev`; none by default with
`AUTH_MODE=oidc`; `*` answers every origin, refused with `AUTH_MODE=dev` or `APP_ENV_KIND=live`,
ADR 0092); the Windows and mobile apps are not affected.

Repairs and field service (seed users, all in development authentication): `support@example.com`
registers and routes repairs; `electronics@example.com` and `mechanic@example.com` work in their
departments; `admin@example.com` creates departments (Repairs → Departments);
`dispatcher@example.com` plans jobs and `technician@example.com` sees only their own ("Jobs").
Photos are JPEG/PNG/WebP up to 12 MB and are stored in the database.

Staff manage the people at a customer under Customers → Contacts, look up a caller with
"Who is calling?" in the helpdesk, and give a contact portal access in the contact form.

## First run: a new company

Without the demo seed (`SEED_DEV_DATA` unset) a new database is empty. Start the app, point it at
the server and choose "Set up a new company" on the sign-in screen (or in the add-environment
dialog). The wizard asks for the company (name, legal name, VAT number, country, currency,
language) and its first administrator, and creates the basics: numbering, a warehouse with its
locations and the price zones Z1-Z5 (units of measure ship with the migrations; no demo
catalogue). It works once, only while no company exists
([ADR 0047](docs/adr/0047-company-bootstrap.md)).

* `AUTH_MODE=dev`: the admin e-mail becomes the dev user and the app signs in as that user.
  `BOOTSTRAP_TOKEN` is optional.
* `AUTH_MODE=oidc`: set `BOOTSTRAP_TOKEN` (a long random string) before starting, or the setup
  endpoint answers 404. The wizard asks for it. Afterwards the administrator signs in through the
  identity provider with the same e-mail address; remove the token from the environment.
  Set `OIDC_ISSUER` and `OIDC_AUDIENCE` (optionally `OIDC_CLIENT_ID` and `OIDC_SCOPES`, default
  `openid profile email`) before signing in: they define a read-only fallback provider
  ([ADR 0055](docs/adr/0055-configurable-identity-providers.md)). Once signed in, an administrator
  of the primary company (the first company created; another one can be made primary with
  `POST /api/v1/admin/companies/{id}/make-primary`) adds database providers in the app
  (Admin > Identity providers) or through the authenticated admin API
  `/api/v1/admin/identity-providers` (permission `identity.admin`). The API
  may start without the variables when the database has providers; with neither, every request
  answers 401 and the bootstrap still works with `BOOTSTRAP_TOKEN`.

Without the app: `curl -X POST localhost:8080/api/v1/setup/bootstrap -H 'content-type:
application/json' -d '{"name": "Acme", "country_code": "BE", "currency": "EUR",
"default_language": "en", "admin_email": "me@acme.example", "admin_display_name": "Me",
"token": "..."}'`.

## Helpdesk writing tools

To enable spelling and grammar checking in Leptos and Flutter, run a self-hosted
[LanguageTool HTTP server](https://dev.languagetool.org/http-server.html) and set
`LANGUAGETOOL_CHECK_URL` on the TradoCraft API to its full `/v2/check` URL. With
containers, use the LanguageTool service hostname on the private network. The API
submits drafts to the self-hosted checker after a short typing pause in a focused Helpdesk
composer. The **Live suggestions** control turns that off for the open editor. **Check spelling
and grammar** also runs the check on demand. The LanguageTool installation supplies the
language resources once per deployment.

For French, you can instead run a separate [Grammalecte server](https://www.grammalecte.net/)
and set `GRAMMALECTE_CHECK_URL` to its full `/gc_text/fr` URL. With both
services configured, French and its regional variants use Grammalecte and other
languages use LanguageTool. Grammalecte returns grammar and typography suggestions
and marks spelling issues. Its text analysis endpoint does not return spelling
replacements. Both Compose files pass the proofreading settings to the API.

Set `WRITING_TOOLS_JSON` to a JSON array of objects with `label` and HTTPS `url`
fields to configure external sites. The default is DeepL Write. Use `[]` to
disable the menu. Agents can select text in a Helpdesk composer and use its context
menu or **Ctrl/Cmd+Shift+Y**. Opening a site copies the selection to the clipboard
for manual pasting. The link itself carries no draft text.

## Documentation

The user documentation is the project [wiki](https://github.com/TradoCraft/TradoCraft/wiki), written for
integrators, administrators and end users. Its pages are the Markdown files in `docs/wiki/`; a workflow
copies them to the wiki when they change on `main`, so change them with a pull request, never in the wiki
itself. `scripts/check-wiki-links.sh` checks the links. The runbooks in `docs/runbooks/` and the decision
records in `docs/adr/` remain the detailed technical references.

## Tests

```bash
cargo test                                   # unit tests + API tests (needs DATABASE_URL, typst)
cd app && flutter analyze && flutter test
```

API integration tests use `sqlx::test`, which creates a throw-away database per test, so
`DATABASE_URL` must point at a server where that user may create databases and roles
(`CREATEDB CREATEROLE`): the portal tests also create the restricted portal role (ADR 0110).

## Changing the API

The Dart client is generated from the Rust code. After changing endpoints or types:

```bash
./scripts/generate-api-client.sh
```

CI fails if `api/openapi.json` or the generated client is out of date.

## License

AGPL-3.0-or-later. See [LICENSE](LICENSE).
