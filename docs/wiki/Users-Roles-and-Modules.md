# Users, roles and modules

**Purpose:** give people access to your company, decide what they may do, and switch whole areas of
the application on or off.

**Who can do it:** `users.admin` (the `admin` role). This permission cannot be switched off with a module.

**Where:** web app, **Admin**, then **Users** or **Modules** (`/app/admin/users`, `/app/admin/modules`).
In the Flutter app: Administration, tabs **Users** and **Modules**.

## How access works

- **Sign-in** is handled by your identity provider (for example Microsoft Entra ID). TradoCraft stores
  no passwords. See [[Sign-in-and-MFA]].
- **A person can belong to several companies**, with different roles in each. Everything on this page
  applies to the company you are signed in to.
- **Roles are fixed.** You pick from the list below; you cannot create or edit roles. A person can have
  several roles and gets the permissions of all of them.
- **Modules** are groups of permissions. A module switched off for the company is closed for everyone,
  on the server as well as on screen. A user can additionally have modules switched off for them alone;
  a user can never get a module the company has switched off.

## Roles that exist

The user editor lists these. Most have friendly names; the four marked * are shown by their
code. The same applies to the modules Purchasing, Configurator and
Reports in the module lists: both apps show their codes (`purchasing`, `configurator`, `reports`).

| Role (code) | Meant for |
|---|---|
| Administrator (`admin`) | Everything. |
| Sales manager (`sales_manager`) | Everything Sales can do, plus rebates, backdated prices, importing configured quotations, designing configurators, prepared answers, repair routing, field planning, delivery closure overrides, releasing production, and scheduling report mails. |
| Sales (`sales`) | Customers, quotations, orders, opportunities, helpdesk (read, write, reply), knowledge base (read), reports, price lists (read), delivery planning. |
| Support (`support`) | First-line customer service: helpdesk, prepared answers, knowledge base writing, repairs and parcels intake, reports (read). |
| Production (`production`) | Production orders (release and run), stock moves, serial numbers, helpdesk notes. |
| Warehouse (`warehouse`) | Receives, issues, transfers and counts stock; goods receipt; ships deliveries. Never sees cost. |
| Product manager (`product_manager`) | Products, prices and price zones, price lists (write), bills of materials, configurator design, standard cost. |
| Workshop (`workshop`) | Works on repairs of their own departments. |
| Technician (`technician`) | Sees and works on their own field jobs only. |
| Dispatcher (`dispatcher`) | Plans field jobs and the planning board, customer closures. |
| Logistics (`logistics`) | Shipping quotes and costs, deliveries (plan and ship), parcels, closure overrides. |
| Viewer (`viewer`) | Read-only access to most areas, the calendar and the ledger included. No to-do list, no audit trail. |
| Finance (`finance`) | Supplier invoices and the three-way match, customer invoices and credit notes (draft and post), preparing payment runs, the ledger (read). |
| Accountant (`accountant`) | The bookkeeping: entries, posting, accounting settings, approving payment runs, e-invoicing settings. Reads customers, products, stock with cost, purchasing, deliveries, production and reports. |
| Purchaser (`purchaser`) * | Suppliers, purchase orders (create and approve), goods receipt, cost. |
| Goods in (`goods_in`) * | The receiving dock: registers and photographs incoming parcels. |
| Repair intake (`repair_intake`) * | Opens parcels, matches announced repairs, routes repairs to departments. |
| Integration (`integration`) * | A service account for another system that pushes in configured quotations. It cannot edit quotations by hand. |
| Deployer (`deployer`) | A service account that brings configuration in: loads packs, imports the product catalogue, installs configurators, sets up price zones, prices and additional fields. No customers, sales documents, stock or administration. |

Permissions are checked in code; the exact mapping is `role_grants` in
[`crates/core/src/auth.rs`](https://github.com/TradoCraft/TradoCraft/blob/main/crates/core/src/auth.rs)
(background: [ADR 0004](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0004-authentication.md),
[ADR 0028](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0028-modules-and-user-admin.md)).
Hovering a role in the editor shows how many permissions it grants.

Every role except Viewer, Integration and Deployer also has the to-do list and can write in the calendar.

Some things only an administrator can do:

- users, service accounts, modules, company settings, identity providers and the audit trail;
- warehouses, put-away rules and count plans, the delivery settings;
- the settings of the helpdesk, the knowledge base, rebates, planning and production, and the repair departments;
- bulk letters and e-mail (mail merge).

Import, packs, document templates and additional fields are for an administrator or a Deployer service account.

## Add a user

1. Open **Admin**, then **Users**, then **New user**.
2. Enter the **E-mail** (the address the person signs in with at the identity provider), and the **Name**.
3. Tick at least one **Role**.
4. Under **Modules**, leave everything ticked, or untick the modules this person should not see.
5. Press **Save**.

**Result:** "User added". The person appears in the list, with a "Not signed in yet" badge, and one
invitation e-mail is queued. It names the company, the roles and the address to sign in with, and
contains no secret. E-mail is sent by the background worker.

Notes:

- If the e-mail address already exists (the person works for another company on the same server),
  TradoCraft only adds them to your company and keeps their existing name.
- The first time the person signs in, their identity-provider account is linked to the user by e-mail
  address, subject to the rule set for the provider (see below).

**Send the invitation again:** open the user with **Edit**, then **Send invitation again**. It is only
offered while the person has not signed in yet and is active.

## Edit roles and modules

1. In the list use the search box (name or e-mail) and the status filter (**All members**,
   **Active members**, **Deactivated members**) to find the person.
2. **Edit**, change the name, roles or module switches, then **Save** ("Saved").

Rules you will meet:

- At least one role and a name are required.
- You cannot remove your own admin role, and you cannot deactivate yourself.
- The company must always keep an active administrator.
- The e-mail address of an existing user cannot be changed here.
- The name of a person who also belongs to another company cannot be changed: the companies share it.
- Changes apply on the person's next request; nothing is cached in a token.
- Removing a module from someone never deletes data.

## The identity link

**Link identity** (on a user row) is only needed when the identity provider uses the rule
**Only existing subjects**. Then nobody is linked by e-mail, and you link each user yourself:

1. Needs the permission `identity.admin` as well; without it the button is not shown.
2. Choose the **Provider** and enter the **Subject (sub)**, the `sub` claim this person has at that provider.
3. **Save**. To clear it, use **Remove link** in the web app; in the Flutter app, save with an empty **Subject**.

Only providers saved in the app can be chosen (not those fixed by the server's configuration). The
provider rules are set in **Admin**, **Identity providers**; see [[Sign-in-and-MFA]].

## Deactivate a user

1. **Edit** the person, untick **Active**, **Save**.
2. A deactivated member can no longer sign in to this company. They disappear from assignment pickers
   but stay in the Users list (filter **Deactivated members**), with their history intact.
3. To bring them back, tick **Active** again.

Deactivation is per company: the person's account at the identity provider and their other companies
are not touched. The server refuses deactivating yourself or the last active administrator.

## Service accounts

A service account is a sign-in for a tool, not for a person: a script that loads a pack, a nightly import, a program that sends in quotations. It has a name and roles, and it signs in with an access key instead of the identity provider. An access key is a long random password for a program. What the tool does appears in the audit trail under the name of the account.

1. Open **Administration → Service accounts** (in the app or the web interface) and choose **New service account**.
2. Give it a name that says what it is for and only the roles the tool needs. For a tool that loads packs or imports the product catalogue that is **Deployer**; for a system that sends in configured quotations, `integration`.
3. Choose **New access key**, say what the key is for and how many days it is valid (1 to 366).
4. Copy the access key and put it in the secret store of the tool. It is shown only this once.

The tool sends the access key with every request:

```bash
curl -sS "$API/api/v1/me" -H "Authorization: Bearer $ACCESS_KEY"
```

- An access key works only in the company in which the account was made.
- To replace an access key, create a new one, change the tool, then **Revoke** the old one. An account can have five valid access keys.
- **Revoke** stops an access key at once. Deactivating the account stops all its access keys and keeps them.
- Each access key shows when it was last used.
- Whatever its roles, a service account cannot manage users, service accounts, access keys or identity providers.
- The second-factor rule for roles does not apply to an access key. Treat it like a password: never in a repository or an e-mail, and only over HTTPS.

## Switch modules on and off for the company

1. Open **Admin**, then **Modules**.
2. The modules appear as a tree: a module sits under the modules it needs. Untick the ones your company
   does not use.
3. Press **Save** ("Modules saved").

**Result:** people no longer see those areas, and the server refuses their requests.

Dependencies are applied for you. Switching a module off also switches off every module that needs it,
and switching one on switches on what it needs; a green line says "Also switches off: ..." or
"Also switches on: ...". The server checks this again and answers with a message if it is violated.

| Module | Needs |
|---|---|
| Customers, Products, Helpdesk, Knowledge base, Accounting, Reports, To-do, Calendar | nothing |
| Sales | Customers, Products |
| Engineering (bills of materials, serial numbers) | Products |
| Inventory | Products |
| Purchasing | Products, Inventory |
| Finance | Purchasing |
| Repairs, Field service | Customers |
| Configurator | Products, Sales |
| Delivery | Sales, Inventory |
| Production | Sales, Inventory, Engineering |

User administration, identity providers, the audit trail, additional fields and data import belong to no
module and cannot be switched off. The customer portal is not affected by module switches.

## Common problems

- **"You cannot remove your own admin role."** Ask another administrator to change your roles.
- **The company has switched a module off, and the user's checkbox is grey.** Switch it on under
  **Modules** first. The checkbox's line of text says "Switched off for the whole company".
- **A new user never receives an invitation.** E-mail is sent by the worker; check for the amber worker
  strip ([[Audit-Trail-and-Worker-Health]]) and the mail setup ([[Mail-and-Mailboxes]]).
- **The first sign-in fails although the user exists.** The identity provider's rule may not allow
  linking by e-mail (for example, no verified e-mail claim). See [[Sign-in-and-MFA]].
- **A user with the right role cannot see an area.** Check the module switches on the company and on
  that user.
- **Not documented yet:** changing a user's e-mail address, and deleting a user (users are deactivated,
  not deleted).
