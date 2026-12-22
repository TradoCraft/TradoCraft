# 0134 — Sending electronic invoices through an access point

**Status:** Accepted (implemented; not yet tried against the real provider, see the end)

**Context.** Documents can be written as Peppol UBL ([ADR 0133](0133-electronic-invoices-from-billing-documents.md)).
Only a certified access point can put them on the Peppol network. A sent invoice cannot be called back,
and a customer that gets one twice may pay it twice or book it twice. So the hard part is not sending but
knowing, after a lost answer, whether it was sent.

**Decision.**

1. **An existing access point, behind a small trait** (`finance::access_point::AccessPoint`: check the
   account, send, ask the progress, look a document up). The first one is Recommand: it takes our XML as it
   is, knows an idempotency key, and can be used for sending only. Receiving stays where it is.
2. **One connection per company** (`finance.einvoice_connections`): the provider's id of the company, `active`,
   `auto_send`, and the name of the secret. The secret itself is a worker variable `EINVOICE_SECRET_<ref>`,
   bound to the company and to the provider's server by `EINVOICE_BIND_<ref>`. That works as for mailboxes
   ([ADR 0054](0054-helpdesk-mailboxes.md)), under other names so that a mailbox or calendar cannot be given this
   secret. Before the first use, after a change or a restart, and once a day the worker
   checks that the account works and belongs to our company number.
   An invoice whose own sender address is another one is only sent when that belongs to the account too.
3. **The API only queues** (`finance.einvoice_transmissions`); posting never waits for the network. A person sends
   to the address they saw: when it changed meanwhile, the API refuses (409). With
   `auto_send`, posting queues in its own transaction. A partial unique index allows one transmission per
   document that is not `failed` or `rejected`.
4. **The worker commits `sending` before it calls.** The row id is the idempotency key, and each attempt
   sends the same stored bytes.

   | Answer | Becomes |
   |---|---|
   | Taken | `accepted`, then `delivered` or `rejected` by asking |
   | Refused because of the document or the recipient | `failed`, for a person |
   | No connection, 429, wrong account, or an error that says nothing went out | `queued` again: after 1, 5 and 15 minutes, then hourly, `failed` after 20 attempts |
   | Anything else: a time-out, a gateway error, an answer that makes no sense, a worker that died | `unknown` |

5. **`unknown` is looked up first**, by document number and recipient, leaving out documents of earlier
   refused attempts. Only when it is not there, and within an hour of the first attempt, is it sent again
   under the same key. The provider does not publish how long it keeps a key, so an hour is deliberately
   short. A refusal of such a repeat proves nothing about the first attempt and leaves it `unknown`. After a
   day a person decides (`POST …/einvoice/resolve`, which names the transmission looked into).
6. **An invoice that waited over an hour is looked up before its first attempt too.** It may come from a
   restored backup, made before it was sent.
7. **After `failed` or `rejected`** the invoice can be sent again: a new transmission, with the XML written anew
   from the corrected data and the same number. When the customer is not on Peppol, another delivery is
   recorded (`POST …/einvoice/record-delivery`).
8. **Live environments use real accounts and all others use test accounts, never the other way round.** Outside
   live the worker also needs `ALLOW_EINVOICES_IN_NON_LIVE=1`. The worker asks the provider which kind the account
   is and does not go by the switch in the settings alone. `envctl clone` deletes the connection and closes
   what was under way.
9. **Polling, no webhooks**: the API need not be reachable from the internet.
10. **The document list says where each invoice stands**, with a filter `einvoice_attention`: failed, rejected,
    not sent, unknown or queued for over an hour, or without confirmation for three days. Administrators get
    one mail per pass about invoices that failed, were rejected, or are unknown for a day.

**Consequences.**

- `delivered` means that the customer's access point has the invoice, not that the customer accepts it.
- Every status change is kept in `finance.einvoice_events`; what a person does is in the audit trail too.
- Changing the provider's company id is refused while invoices are under way with it.
- The plan's separate check of the recipient was left out: the provider makes it at each send, and the API
  has no secret to ask with.
- **Not verified:** the adapter was written after the provider's published source code and is tested against a
  server that imitates it. Before the first real invoice, the [runbook](../runbooks/peppol-sending.md) has a
  trial with a test account. It must confirm how long a key is kept and that the XML is passed on unchanged.
