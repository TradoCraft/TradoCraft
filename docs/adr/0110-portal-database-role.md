# 0110 — A database role for the portal server

**Status:** Accepted (follows up [ADR 0050](0050-portal-surface.md), "Later")

**Context.** The customer-facing server (`apps/portal-api`) has its own connection string,
`PORTAL_DATABASE_URL`, but nothing gave it a role to use: every installation connected it as the
owner of the database, like the staff API and the worker. A flaw in one customer-facing route (a
missing `WHERE`, an injection, a query layer that trusts an id) could then read or change any
table: invoices, purchasing, prices, staff accounts. The portal's query layers already filter by
the signed-in contact; the database should stop what those filters miss.

Options considered:
* *A migration that creates the role and grants it.* Creating a role needs `CREATEROLE` and a
  password, both outside what a migration should hold; roles belong to the whole cluster, so a
  second database on the same server (a test environment, `envctl clone`) would share and fight
  over it.
* *Grants written once by the operator.* Every migration that adds a table the portal uses would
  need a manual step, and nothing would notice a forgotten one until a customer hit it.
* *Row-level security.* Defence in depth for tenant isolation (ADR 0003); it does not stop a
  customer-facing route from reaching a staff table, and it is a larger change.

**Decision.**
1. The operator creates a login role once (`CREATE ROLE tradocraft_portal LOGIN PASSWORD ...`)
   and sets `PORTAL_DATABASE_URL` to it. The name can be changed with `PORTAL_DB_ROLE`.
2. The grants live in one file, `crates/core/sql/portal_grants.sql`. The staff API applies it after
   every migration run (at start and in `tradocraft-api migrate`) if the role exists, so a new
   table is covered as soon as the release that uses it starts. It first revokes everything the
   role holds in the database and then grants the list, so a right that was added by hand or
   dropped from the list disappears. Several API instances starting together take an advisory
   lock.
3. The list follows what the portal handlers and the triggers they fire do, table by table:
   reading and writing portal sessions, tickets, knowledge-base votes, announced repairs, order
   confirmations and priority requests, mailing opt-outs and survey answers; reading what those
   screens show; inserting audit events, chatter messages and the planning marks the order
   trigger writes. It reads staff names, e-mail addresses and memberships (`core.users`,
   `core.user_companies`): ticket pages show who answered, and a customer's reply mails the staff
   watching the ticket. It reads the prepared answers, because the acknowledgement and rule mails
   use them, and of a quotation only the number, revision and total such an answer can name. Where a
   whole table would be too much, the grant names columns: waiting e-mails can be queued and
   counted but their text (login links) not read, and of a contact only the preferences and of a
   knowledge base entry only the counters can be changed. Nothing
   on finance, purchasing, pricing, products, the rest of quotations, opportunities, identity
   providers, or any DELETE apart from used login links. Functions keep PostgreSQL's
   default `EXECUTE` for everyone; none of ours is `SECURITY DEFINER`.
4. The portal server checks its role at start: it refuses to start with a restricted role that has
   no rights yet (the staff API has not run with it), and warns when it connects as a superuser
   or as the owner of the tables.
5. Tests run as the role. The portal server's own tests connect as `tradocraft_portal`, and in the
   staff API's test suite the customer-facing routes (`/api/v1/portal`, `/public/`, `/csat/`,
   `/mailing-unsubscribe/`) are served by a copy of the app on a pool that signs in as the role.
   Every existing portal, knowledge-base, survey, repair and order test therefore fails with
   "permission denied" when a grant is missing. A separate test checks that staff tables, DDL and
   deletes are refused and that granting again takes away a right added by hand. Removing any
   statement from the grants file fails at least one test; an automation rule's mail, whose
   failure is only logged, has a test that checks the mail itself.

**Consequences.**
* Existing installations keep working unchanged until the operator creates the role; the portal
  server then still warns at start that it runs with full rights.
* A change to a portal handler that touches a new table needs a line in the grants file; the tests
  above say which.
* `envctl` clones are made with `--no-acl`, so the copy carries no grants; the
  `tradocraft-api migrate` that `envctl clone` runs on it grants them again when the role exists
  on that server.
* The role can still read what the portal screens need across companies (contacts, tickets,
  companies); keeping one company's portal out of another's rows is the query layers' job, and
  row-level security's later.
