# Architecture

For developers and technical integrators: how TradoCraft is built up and how it works. You do not need these pages to
install or use it.

| Page | What it shows |
|---|---|
| This page | the programs, the database and the outside services |
| [[Code-and-Data-Structure]] | the Rust crates and the core tables |
| [[How-it-Works]] | one request, one sale and one e-mail from start to end |

Click a diagram to see it at full size.

## The system

![Architecture diagram: staff app, customer portal and MCP client each talk to their own server; the servers and the worker share PostgreSQL and a file store; the worker talks to mail, Peppol and calendar services](images/system.svg)

- **One codebase, several programs.** The staff API (`apps/api`), the customer portal server (`apps/portal-api`), the
  worker (`apps/worker`) and the optional MCP server (`apps/mcp`) are built from the same crates and share one
  PostgreSQL database.
- **The staff API owns the database schema.** It runs the migrations when it starts.
- **The portal server is the one meant for the internet.** It contains only customer routes, so there is no staff route
  to reach. Give it its own restricted database role with `PORTAL_DATABASE_URL`; without it, it logs a warning and uses
  the main role.
- **The Flutter portal needs its address.** It calls the staff API on port 8080 unless `PORTAL_API_URL` is set when it is
  built.
- **The worker does the background work:** mail, imports, service deadlines, material planning, scheduled reports,
  electronic invoices, calendar sync, automatic depreciation and planned cycle counts. It finds its work in PostgreSQL; there is no separate message queue.
- **Calendar sync and VAT number lookup only run in a live environment.** Electronic invoices can also be sent from
  another environment, but only with a test account.
- **The MCP server** lets an AI client read one order on behalf of a staff user. It listens on the local machine only.

## More detail

- [Architecture decision records](https://github.com/TradoCraft/TradoCraft/tree/main/docs/adr): why things are built
  this way.
- [[Configuration-Reference]]: every setting named here.

## About the diagrams

The diagrams were drawn from the source code of 2 January 2027 and do not update themselves. Each one is made with
Archify from a JSON file in
[`docs/diagrams/`](https://github.com/TradoCraft/TradoCraft/tree/main/docs/diagrams), which also names the source lines
behind every box. To change one, edit its JSON file, export it again as SVG and replace the picture in
`docs/wiki/images/`.
