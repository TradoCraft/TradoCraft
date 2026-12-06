# Administrator guide

This guide is for the person who runs one company's TradoCraft day to day: you manage users, roles,
modules, prices, attributes, warehouses, helpdesk rules and reports. You do not install or upgrade
the server; that is the integrator's job (see [[Integrator-Guide]]).

## What "administrator" means here

TradoCraft has fixed roles; there are no custom roles. The `admin` role holds every permission. Most
administration screens are opened by one permission each, so another role can be allowed into one
area without being a full administrator (for example, `product_manager` can edit price zones and
attributes). The details are in [[Users-Roles-and-Modules]].

Where to find things in the web app (`/app/admin/<section>`; **Admin** in the navigation). A section
only appears when you hold its permission:

| Section | Permission | Page |
|---|---|---|
| Users | `users.admin` | [[Users-Roles-and-Modules]] |
| Modules | `users.admin` | [[Users-Roles-and-Modules]] |
| Company (logo, quotation layout, autosave, content languages, interface translations) | `users.admin` | [[Company-Settings]], [[Translations-and-Languages]] |
| VAT rates | `users.admin` | [[Company-Settings]] |
| Price zones | `prices.write` | [[Prices-and-Price-Lists]] |
| Attributes, Site baseline types | `products.write` | [[Attributes-and-Products]] |
| Identity providers | `identity.admin` | [[Sign-in-and-MFA]] |
| Audit trail | `audit.view` | [[Audit-Trail-and-Worker-Health]] |
| Import | `imports.admin` | [[Importing-Data]] |

Other areas an administrator sets up live outside the Admin screen: price lists (**Price Lists**),
warehouses (**Inventory**, then **Warehouses & UoMs**), delivery closure settings (**Delivery Notes**,
then **Closure settings**), helpdesk settings (**Helpdesk**, then **Settings & SLA**) and reports
(**Reports**). The Flutter app has the same Administration sections as tabs.

## First-week checklist

Work through these in order. Each step names the page that explains it.

1. **Sign in and check your own access.** Confirm you can open **Admin**. If your company uses
   multi-factor sign-in, see [[Sign-in-and-MFA]].
2. **Check the environment banner and the worker strip.** If the amber strip says no background worker
   runs, e-mail is not being sent; tell the integrator. See [[Audit-Trail-and-Worker-Health]].
3. **Switch off modules the company does not use.** [[Users-Roles-and-Modules]].
4. **Create the people.** Add each user, give roles, and send the invitation. [[Users-Roles-and-Modules]].
5. **Company settings.** Upload the logo, choose the content languages and the default language,
   check the VAT rates for your countries. [[Company-Settings]], [[Translations-and-Languages]].
6. **Prices.** Create the price zones, then enter or import zone prices. Build the first price list.
   [[Prices-and-Price-Lists]].
7. **Products and attributes.** Define the extra attributes your products need; check units, safety stock
   and order multiples. [[Attributes-and-Products]].
8. **Warehouses.** Create warehouses and locations before anyone receives stock; set the delivery
   closure policy. [[Warehouses-and-Numbering]].
9. **Helpdesk.** Teams, business hours, SLA times, mailboxes, prepared answers and automation rules.
   [[Helpdesk-Setup]] and [[Mail-and-Mailboxes]].
10. **Bring in existing data** (customers, products, prices) if you have not yet. [[Importing-Data]].
11. **Reports.** Build or review the shared reports and set up scheduled mail. [[Reports-and-Scheduled-Mail]].
12. **Know where to look when something goes wrong.** The audit trail, the worker strip and
    [[Troubleshooting]]. Make sure someone has confirmed that backups run ([[Backup-and-Restore]]).

## Related pages

- [[Getting-Started]] and the other user guides describe what your colleagues do with the setup.
- [[Customer-Portal-Setup]] and [[Document-Templates]] are integrator topics you may be asked about.
- Why things are built the way they are: the
  [architecture decision records](https://github.com/TradoCraft/TradoCraft/tree/main/docs/adr).
