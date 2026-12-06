# Integrator guide

You are the integrator: you install TradoCraft at a customer, connect sign-in and mail, import the company's data and hand over to the administrator. This page gives the order of work. Each step links to a page with the commands.

TradoCraft is pre-1.0. Interfaces, configuration and the database schema can still change in a minor release, so read the [changelog](https://github.com/TradoCraft/TradoCraft/blob/main/CHANGELOG.md) before every upgrade.

> **Important.** The packaged Docker setup and the Windows demo are for local evaluation only: they use development sign-in, which trusts a header sent by the client. Never expose them to a network. A real installation needs `AUTH_MODE=oidc` and your own secrets; see [[Install-with-Docker]] and [[Sign-in-and-MFA]].

## Checklist

1. **Check requirements.** Machine, ports, disk, browsers and clients: [[Requirements-and-Sizing]].
2. **Evaluate first (optional).** Show the customer the product on a Windows PC without installing a server: [[Try-it-on-Windows]].
3. **Install the services.** PostgreSQL, API, customer portal server, worker, web: [[Install-with-Docker]]. All variables: [[Configuration-Reference]].
4. **Create the company.** The setup wizard and the first administrator: [[First-Run-and-Bootstrap]].
5. **Connect sign-in.** Identity provider, user linking, staff MFA: [[Sign-in-and-MFA]].
6. **Connect mail.** Outgoing mail and helpdesk mailboxes (Microsoft 365 or IMAP/SMTP): [[Mail-and-Mailboxes]].
7. **Publish the customer portal** if the customer wants one: [[Customer-Portal-Setup]].
8. **Adapt the document templates** (quotations, order confirmations): [[Document-Templates]].
9. **Import the customer's data.** Customers, contacts, suppliers, products, stock, open orders: [[Importing-Data]] and [[Import-Entity-Reference]].
10. **Set up a test environment** to rehearse imports and upgrades: [[Environments-and-Testing]].
11. **Set up backups and test a restore** before go-live: [[Backup-and-Restore]].
12. **Go live** (see the list below).
13. **Hand over** to the administrator: [[Users-Roles-and-Modules]], [[Company-Settings]] and the rest of the Administrator guide.
14. **Upgrade later** and verify what you downloaded: [[Upgrading-and-Verifying-Releases]].

When something does not work, start at [[Troubleshooting]].

## Go-live checks

Tick each item before the customer starts working:

- `AUTH_MODE=oidc` and `SEED_DEV_DATA` not `true` (see [[Configuration-Reference]]).
- `APP_ENV_KIND` is `live` (the default). Outside `live`, e-mail is only written to files.
- `BOOTSTRAP_TOKEN` removed after the company exists ([[First-Run-and-Bootstrap]]).
- An administrator can sign in through the identity provider ([[Sign-in-and-MFA]]).
- The worker runs and the mailbox line in the app shows "E-mail last fetched" ([[Mail-and-Mailboxes]]).
- A backup was taken and a restore was verified ([[Backup-and-Restore]]).
- Only the customer portal server (if used) is reachable from the internet; the API stays internal ([[Customer-Portal-Setup]]).

## Not documented yet

A production reference for TLS, the reverse proxy and a hardened Compose file is not part of the repository. The shipped Compose files are for evaluation and development. Until it exists, treat a production deployment as a project of its own and read [ADR 0050](https://github.com/TradoCraft/TradoCraft/blob/main/docs/adr/0050-portal-surface.md) and the comments at the top of [docker-compose.yml](https://github.com/TradoCraft/TradoCraft/blob/main/docker-compose.yml).
