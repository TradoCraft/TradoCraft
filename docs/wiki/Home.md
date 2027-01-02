# TradoCraft documentation

TradoCraft is a self-hosted CRM, quotation, order, helpdesk, purchasing and production system for
small and medium manufacturing and service companies. This wiki is for the people who run it and use it,
and for developers who want to know how it is built.

## Which guide is for me?

| You are | You will | Start here |
|---|---|---|
| **Integrator** | install TradoCraft, connect sign-in and mail, import the company's data, set up backups, upgrade | [[Integrator-Guide]] |
| **Administrator** | manage users, modules, prices, helpdesk rules and reports for a company | [[Administrator-Guide]] |
| **End user** | work with customers, quotations, orders, tickets and to-dos every day | [[User-Guide]] |
| **Developer** | see how TradoCraft is built up and how it works, in diagrams | [[Architecture]] |

Customers who use the customer portal do not need documentation: the portal explains itself. The
integrator sets the portal up ([[Customer-Portal-Setup]]).

## Quick links

- Installing for the first time: [[Install-with-Docker]], then [[First-Run-and-Bootstrap]].
- Just want to look around: [[Try-it-on-Windows]].
- Moving a company's data in: [[Importing-Data]] and [[Import-Entity-Reference]].
- Something is wrong: [[Troubleshooting]].
- Every setting: [[Configuration-Reference]].

## Other places

- [Changelog](https://github.com/TradoCraft/TradoCraft/blob/main/CHANGELOG.md): what changed in each release.
- [Releasing and verifying a download](https://github.com/TradoCraft/TradoCraft/blob/main/docs/RELEASING.md).
- [Architecture decision records](https://github.com/TradoCraft/TradoCraft/tree/main/docs/adr): why things are built the way they are (for developers).

## About this wiki

The pages are written in the repository, in `docs/wiki/`, and copied here when they change on `main`.
Do not edit pages in the wiki itself: the next copy overwrites them. To fix or add a page, open a pull
request against `docs/wiki/`. Where a page says "Not documented yet", the feature or the information could
not be verified when the page was written.
