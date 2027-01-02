# Integrator guide

You are the integrator: you install TradoCraft at a customer, connect sign-in and mail, import the company's data and hand over to the administrator. This page gives the order of work. Each step links to a page with the commands.

TradoCraft is pre-1.0. Interfaces, configuration and the database schema can still change in a minor release, so read the [changelog](https://github.com/TradoCraft/TradoCraft/blob/main/CHANGELOG.md) before every upgrade.

> **Important.** The packaged Docker setup and the Windows demo are for local evaluation only: they use development sign-in, which trusts a header sent by the client. Never expose them to a network. A real installation needs `AUTH_MODE=oidc` and your own secrets; see [[Install-with-Docker]] and [[Sign-in-and-MFA]].

## Checklist

1. **Check requirements.** Machine, ports, disk, browsers and clients: [[Requirements-and-Sizing]].
2. **Evaluate first (optional).** Show the customer the product on a Windows PC without installing a server: [[Try-it-on-Windows]].
3. **Install the services.** PostgreSQL, API, customer portal server, worker, web: [[Install-with-Docker]]. With a managed database instead of the container: [[External-PostgreSQL]]. All variables: [[Configuration-Reference]].
4. **Create the company.** The setup wizard and the first administrator: [[First-Run-and-Bootstrap]].
5. **Connect sign-in.** Identity provider, user linking, staff MFA: [[Sign-in-and-MFA]].
6. **Connect mail.** Outgoing mail and helpdesk mailboxes (Microsoft 365 or IMAP/SMTP): [[Mail-and-Mailboxes]].
7. **Publish the customer portal** if the customer wants one: [[Customer-Portal-Setup]].
   Other connections, if the customer wants them: calendars of Microsoft 365 or Google ([[Calendar]]), and sending invoices over Peppol ([runbook](https://github.com/TradoCraft/TradoCraft/blob/main/docs/runbooks/peppol-sending.md), settings in [[Quotations-and-Orders]]).
8. **Adapt the document templates** (quotations, order confirmations): [[Document-Templates]]. A company's own templates can be stored through the API and travel in a pack.
9. **Import the customer's data.** Customers, contacts, suppliers, products, stock, open orders: [[Importing-Data]] and [[Import-Entity-Reference]]. Coming from another system: see *Migrating from another system* below, with additional fields for the columns only this company has ([[Custom-Fields]]).
10. **Set up a test environment** to rehearse imports and upgrades: [[Environments-and-Testing]].
11. **Set up backups and test a restore** before go-live: [[Backup-and-Restore]].
12. **Go live** (see the list below).
13. **Hand over** to the administrator: [[Users-Roles-and-Modules]], [[Company-Settings]] and the rest of the Administrator guide.
14. **Upgrade later** and verify what you downloaded: [[Upgrading-and-Verifying-Releases]].

When something does not work, start at [[Troubleshooting]].

## Packs: your configuration as a file

Product families, price zones and their markups on supplier prices, site baseline types, attribute definitions, match rules, saved import mappings, configurators and the company's own document templates can be kept in one JSON file, a pack, and loaded into any environment as often as you like ([ADR 0114](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0114-integrator-packs.md) has the format and an example). Keep the pack in your own repository; TradoCraft ships none.

By hand, an administrator loads a pack under **Administration → Packs**, in the app or the web interface: choose the file, read what loading it would do (problems are listed first), then press **Load pack**. The packs the company holds are listed below with their version.

From a script, for example your deployment pipeline:

1. Check the pack. Nothing is stored, and the answer lists every item with `created`, `updated`, `unchanged` or `error`:

   ```bash
   curl -sS -X POST "$API/api/v1/packs/load?dry_run=true" -H "Authorization: Bearer $ACCESS_KEY" -H "Content-Type: application/json" --data @acme-pack.json
   ```

2. Load it. With one refused item nothing is stored and the answer is 422 with the problems:

   ```bash
   curl -sS --fail-with-body -X POST "$API/api/v1/packs/load" -H "Authorization: Bearer $ACCESS_KEY" -H "Content-Type: application/json" --data @acme-pack.json
   ```

3. See what is loaded, with the version: `GET /api/v1/packs`.

`$ACCESS_KEY` is the access key of a service account ([[Users-Roles-and-Modules]], section *Service accounts*) with the role **Deployer**, which is made for this: it may load packs and nothing of customers, sales documents or administration. Rehearse on a test environment first ([[Environments-and-Testing]]).

To start a pack from an installation you configured by hand, or to move a configuration from a test environment to the live one, export it: **Administration → Packs → Export as a pack**, or

```bash
curl -sS --fail-with-body "$API/api/v1/packs/export?code=acme-drives&name=Acme%20drives&version=2027.03" -H "Authorization: Bearer $ACCESS_KEY" -o acme-pack.json
```

The file holds every product family, price zone with its markups, site baseline type, attribute definition, match rule and saved import mapping of the company, the active revision of every configurator in use and the company's own document templates. It is indented and always in the same order, so a second export shows up in your repository as a readable difference. Remove what does not belong to your pack before you commit it: the export takes everything, also what another pack or a colleague added. A configurator that is switched off or has no active revision is not exported.

- A pack can be up to 50 MiB and holds at most 500 items of each kind.
- Loading the same pack again changes nothing. A new version changes only what differs.
- A configurator in a pack becomes the active revision. If somebody has a draft of that configurator open, the load is refused: activate or discard the draft first.
- Markups name suppliers and product families by their codes. Suppliers are not part of a pack: import them first and give each one a code, or the markups are refused. A zone's entry lists all its markups; one you leave out is removed. Loading markups changes no price until somebody applies the proposal on the zone.
- A document template in a pack is its `name` and its Typst source as `lines` ([[Document-Templates]]). It is not checked until a document is made with it, so make one after the load. To return to the shipped layout, delete the company's template; taking it out of the pack does not.
- An item you remove from the pack stays in the installation. Set `"active": false` to retire a family or an attribute definition.

## Migrating from another system

The customer's previous system gives you files: one for customers, one for contact persons, one for products, one or more for prices. Its columns are not ours. This is how to bring them in without editing the files by hand, and how to keep that work as a file of your own.

**1. Sort the columns of each file into three groups.** Do this on paper or in a spreadsheet first.

- *General fields* that every company has: a name, an address, a delivery address, a VAT number, a telephone number, a blocked flag, payment terms, a product code and description. These map to fields of the standard records. [[Import-Entity-Reference]] lists the fields of each entity.
- *Company-specific fields* that mean something to this company only: a service region, a maximum weight, a "price on request" flag. These become **additional fields** (step 2), so they are stored, shown, imported and exported without becoming part of the standard records.
- *Columns to leave out*: the old system's bookkeeping (who created or last changed the row and when, deletion and archive flags, sync timestamps and logs), values the old system calculated from other columns, and columns that are empty in practice. A column you do not map is ignored. An archive or deletion flag is not imported but is useful as a condition to skip rows (step 3).

When in doubt, ask whether somebody will look at the value or search on it next year. If not, leave it out; the old export remains with the project files.

**2. Define the additional fields.** Under Administration, Additional fields, for customers, contacts, suppliers or products: a key (`service_region`), a type (text, number, yes/no, date or choice) and a label per language ([[Custom-Fields]]). For a choice, enter the option values as you want them stored, not necessarily as the old system writes them: step 3 can translate. You can also create them from the import wizard while you map a file: a column left on Ignore offers **New additional field…**, and **New additional fields for unpaired columns…** creates several at once, with a key, label and kind proposed from the header and the values ([[Importing-Data]], *Help with columns*).

**3. Build one saved mapping per file.** In the import wizard ([[Importing-Data]]), on a test environment ([[Environments-and-Testing]]):

- Map each general column to its field and each company-specific column to its additional field (`cf_<key>`). The field list puts the fields a header suggests by its parts first, and offers every company language of the per-language fields (`name_<language>`), also when the file writes the language another way.
- *Translate codes.* The old system writes `A`, `B`, `C` in a column `Payment code` where we want a number of days: map the column to `payment_terms_days` and translate `A` to `30`, `B` to `60`, with "report an error" for anything else, so a code you did not know about stops the check instead of slipping in.
- *Read dates* as the old system writes them (`DD/MM/YYYY`, with or without a time).
- *Look up the other system's ids.* A contacts file names its customer by the old system's customer id. Map that column to `customer_code` with a lookup in customers and the source name you chose (below). The same goes for a prices file that names products by the old id.
- *Fixed values* fill a field the file does not have: the price zone of a price file, a starting date, the source name.
- *Skip rows* by condition, for example the rows the old system marked as archived or deleted.
- *Keep the old system's id.* Map its id column to `external_id` and give `external_source` a fixed value, one short name for that system that you use in every mapping (for example `legacy`). The id is stored with the record as an external reference. That is what the lookups of the later files use, and it lets you import a corrected file again and match on the id even where codes changed.

Save each mapping under a name that says which file it is for.

**4. Import in order: customers, then contacts, then products, then prices.** A lookup can only find a record that exists and has its external id, so the files that others refer to go first: contacts refer to customers, prices refer to products. Reference data the mappings name (price zones, product families, VAT regimes) must be there before the first file; configure it or load it with a pack (above). The complete order, with stock and open documents, is in [[Importing-Data]], section *Cutover procedure*.

**5. Check before you import.** Every file: run the check (a dry run stores nothing), read the counts and the error report, correct the mapping or the file, and check again until it is clean. Then import. Do the whole sequence on the test environment first.

**6. Export the profile and take it to the live installation.** When the mappings are right, choose **Export profile…** in the wizard, tick the mappings of this migration and save the file. Keep it with the customer's project files, outside the application: in your own repository or project folder, next to the notes of step 1. On the live installation choose **Import profile…**, read what it would do (which additional fields and mappings it creates, what exists already and is kept, any problem) and import it. Then run the files there with the same mappings, in the same order, each with a check first. The profile is also your starting point for the next customer who comes from the same system. Details and the script version: [[Importing-Data]], section *Import profiles*.

**7. What a profile does not carry.** Only the set-up travels: the mappings and the definitions of the additional fields they use. Not the data, not the external ids already stored, not price zones, price lists, product families or other reference data (a pack carries configuration; data is imported), and not users or permissions. An additional field that already exists on the target is never changed by an import, so if the live company defined a field differently, align it by hand before you rely on the mapping.

## Go-live checks

Tick each item before the customer starts working:

- `AUTH_MODE=oidc` and `SEED_DEV_DATA` not `true` (see [[Configuration-Reference]]).
- `APP_ENV_KIND` is `live` (the default). Outside `live`, e-mail is only written to files.
- `BOOTSTRAP_TOKEN` removed after the company exists ([[First-Run-and-Bootstrap]]).
- An administrator can sign in through the identity provider ([[Sign-in-and-MFA]]).
- If the customer makes invoices in TradoCraft: the company's id is in `CUSTOMER_BILLING_LIVE_COMPANIES` of the API. Without it, posting an invoice or credit note in a live environment is refused. First check that sending the invoices and handing them over to the accounting work ([[Configuration-Reference]]).
- The worker runs and the mailbox line in the app shows "E-mail last fetched" ([[Mail-and-Mailboxes]]).
- A backup was taken and a restore was verified ([[Backup-and-Restore]]).
- Only the customer portal server (if used) is reachable from the internet; the API stays internal ([[Customer-Portal-Setup]]).

## Not documented yet

A production reference for TLS, the reverse proxy and a hardened Compose file is not part of the repository. The shipped Compose files are for evaluation and development. Until it exists, treat a production deployment as a project of its own and read [ADR 0050](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0050-portal-surface.md) and the comments at the top of [docker-compose.yml](https://github.com/TradoCraft/TradoCraft/blob/main/docker-compose.yml).
