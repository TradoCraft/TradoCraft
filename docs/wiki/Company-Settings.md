# Company settings

**Purpose:** the settings that apply to your whole company: logo, quotation layout, autosave, content
languages, interface translations, VAT rates and the portal address.

**Who can do it:** `users.admin` (the `admin` role), for everything on this page. VAT rates can only be
changed by an administrator of the **primary company** (at first the first company created; its administrator can hand this over to another company).

**Where:** web app, **Admin**, then **Company** (`/app/admin/company`) and **VAT rates**
(`/app/admin/vat`). In the Flutter app: Administration, tabs **Company**, **Translations** and
**VAT rates**.

The **Company** screen holds, from top to bottom: Company logo, Quotation item layout, Draft autosave,
Content languages and Interface translations. The last two are explained in
[[Translations-and-Languages]].

## Company logo

The logo is printed in the header of price lists (PDF; the Excel export has no logo) and can be switched
off per price list.

1. Open **Admin**, then **Company**, **Choose file**.
2. Pick a PNG, JPEG or SVG of at most 512 KB. The type is recognised from the file's first bytes, not its
   name, and an SVG with scripts or outside references is refused.
3. The preview and "image/png · 12 KB" style details appear; the message says "Logo saved".

To remove it: **Remove logo**, then confirm. Problems: "The file is larger than 512 KB." and "Only PNG,
JPEG or SVG files are accepted." are shown without anything being uploaded.

## Quotation item layout

**Single line per item** (switch): quotations show each item on one compact row, with the remarks in a
dialog. Switched off, the remark fields are shown on a second line. It saves as soon as you change it
("Company settings saved") and applies to everybody in the company.

## Draft autosave

**Draft autosave** sets the default interval for autosaving open drafts: Off, 1, 2, 5, 10, 15 or 30
minutes (the server accepts 0 to 120; the default is 5). Users can override it in their own preferences.
It saves as soon as you pick a value.

## VAT rates

TradoCraft looks up VAT rates from rules per country, so a multi-country company needs no manual rate
on every record. Products carry a VAT category (default `standard`) and an optional rate override; the
rate that applies is resolved from your company's country rules on the price date. The design is in
[ADR 0071](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0071-country-vat-defaults.md).

The rules are shared by all companies on the server. That is why only an administrator of the primary company
can change them; for others the server refuses it with a message.

1. Open **Admin**, then **VAT rates**. The list shows the rules of one country; the **Country code**
   filter starts with your company's country.
2. **Add VAT rate**, or **Edit** or **Delete** a row.
3. Fields: **Country code** (two letters), **Category** (Standard, Intermediate, Reduced, Zero rate,
   Construction (renovation)), **Rate (%)**, **Min. building age (years)** (only for Construction, 1 to
   200), **Start date** (YYYY-MM-DD), **End date (optional)**, **Notes**.
4. Tick **Close previous open rule automatically** when a new rate replaces the one that is still open;
   the old rule's end date is set for you. If the new rate has an end date, the old rate comes back the
   day after it, as a rule of its own, if it was still valid then. A rule that starts the same day as the
   new one is replaced.

**Result:** "Saved". A change of rate is a new rule with a start date, so documents already priced keep
their rate.

What to know:

- Rules for the same country and category cannot overlap in time; the server answers "VAT rate period
  overlaps an existing rule for this country and category".
- Without a standard rate for the date, quotations, purchase orders and supplier invoices that need one
  are refused. A missing Reduced or Intermediate rate takes the Standard rate. Deleting a temporary rate
  does not bring the old rate back for that time: add or edit a rule to cover it.
- The EU member states, Northern Ireland (`XI`) and a few other countries (GB, CH, NO, IS, US, CA, AU)
  come pre-filled. Check the ones you use against your own tax advice before relying on them.
- The Construction category is for renovation work on a building of a minimum age (for example a
  reduced rate on private dwellings). It is applied to quotations for installation work when the
  opportunity records the building's construction year.
- For a customer with a VAT number, quotations for installation work in the company's own country
  default to domestic reverse charge (0 % VAT) unless overridden on the quotation.

### VAT number checks

When someone enters a VAT number on a customer or supplier, TradoCraft checks the format and (for 19 EU
countries) the check digits as they type, and warns about duplicates. A **Check VAT number (VIES)** button
on the customer (**VIES Lookup** on the supplier; **Look up in VIES** in the Flutter app) asks the EU's VIES service and can fill in name and
address. The lookup never blocks saving. It works in the live environment only; in a test or tutorial
environment it answers "unavailable". There is nothing to configure in the Administration screens; the
service address is a server setting (see [[Configuration-Reference]]). Background:
[ADR 0058](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0058-vat-number-validation-and-lookup.md).

## Content languages and translations

See [[Translations-and-Languages]].

## Portal address

Customer portal links in e-mails (login links, satisfaction surveys, unsubscribe links) point at the
company's portal address. **Not documented yet:** there is no field for the portal address in the
Administration screens or in the API; it is set at the database level. See [[Customer-Portal-Setup]]
(integrator). The portal server must be restarted after the address changes.

## Company name, address and country

**Not documented yet:** the company's name, address, country and default language are created by the
first-run setup ([[First-Run-and-Bootstrap]]). There is no Administration screen to edit them later.
(The default language can be changed under Content languages.)

## Other settings that live elsewhere

| Setting | Where | Page |
|---|---|---|
| Warehouses, delivery closure policy, GS1 prefix; how documents are numbered | Inventory, Delivery | [[Warehouses-and-Numbering]] |
| Time zone of the company | Calendar, settings | [[Calendar]] |
| IBAN and e-invoicing | Finance, E-invoicing | [[Quotations-and-Orders]] |
| Chart of accounts, journals, fiscal years | Accounting | [[Bookkeeping]] |
| Additional fields | Admin, Additional fields | [[Custom-Fields]] |
| Layout of documents | Admin, Document templates | [[Document-Templates]] |
| Helpdesk teams, SLA, business hours, mailboxes | Helpdesk, Settings & SLA | [[Helpdesk-Setup]] |
| Identity providers and sign-in rules | Admin, Identity providers | [[Sign-in-and-MFA]] |
| Outbound mail settings | server configuration | [[Mail-and-Mailboxes]] |

## Common problems

- **A section is missing from Admin.** You do not hold its permission; see [[Users-Roles-and-Modules]].
- **A VAT rate will not save and the message names the primary company.** Ask an administrator of that company.
- **The logo is not on the price list.** The price list has **Show logo** switched off, or you are
  looking at the Excel export, which never has a logo.
- **A VAT rule will not save with "overlaps".** End the open rule first or tick **Close previous open
  rule automatically**.
