# How it works

Three paths through the code: one request, one sale and one e-mail. They show the patterns that the rest of
TradoCraft follows. For the parts themselves, see [[Architecture]] and [[Code-and-Data-Structure]].

## How one change is saved

The example is sending an order confirmation, `POST /api/v1/orders/{id}/send` (`send_order` in
`crates/sales/src/orders.rs`).

![Sequence diagram: the API checks the user, opens one transaction, writes the order, mail, audit event and chatter entry, commits, and the worker sends the mail later](images/request.svg)

- **Rights come first.** The token and the company membership are checked before the handler runs. The handler's first
  line then asks for the right it needs, here `orders.write`.
- **One transaction per business change.** The order, the queued mail, the audit event and the chatter entry are saved
  together or not at all. Other modules are called as Rust functions that take the same open transaction.
- **A refusal changes nothing.** An order that is no longer a draft, or a customer without an e-mail address, gives a
  409 and the transaction is rolled back.
- **Mail is sent later.** The API only queues the mail. The worker sends it on a later pass, every 30
  seconds by default.
- **Files are outside the transaction.** The PDF goes to the file store before the commit. If the commit fails, the
  worker removes the unused file after 24 hours.

## From quotation to paid invoice

![Workflow diagram: a sale runs from quotation through order, production or stock, delivery and invoice to a paid invoice, with the points where it can be refused](images/order-to-cash.svg)

- **Confirming an order reserves no stock.** Stock is reserved per order line, also after the goods were built for that
  order.
- **Shipping writes the stock ledger.** Only orders that are confirmed, ready for shipping or partially shipped can ship.
  Stock moves are never changed; a mistake is corrected with a new move.
- **Posting in a live environment is off until enabled.** The API answers 403 unless the company is listed in
  `CUSTOMER_BILLING_LIVE_COMPANIES`.
- **Automatic posting is a company setting, off by default.** Without it the invoice is still posted, but it gets no
  journal entry and no payment state. With it on, a closed period refuses the invoice. The Accounting module has to be on as well: when it is switched
  off, nothing is booked, whatever the setting says.
- **"Paid" is calculated, not stored.** An invoice is paid when its open balance in the ledger is zero.

Rejected quotations, credit notes and electronic invoices are left out of this picture.

## The life of an outgoing e-mail

![State diagram: a queued mail is locked by the worker and becomes sent, goes back to queued after an error, or becomes failed](images/mail-queue.svg)

- **The database knows three states:** `queued`, `sent` and `failed`. The boxes marked "failed" are the same state with a
  different reason, kept in `delivery_error`.
- **Several workers can run at once.** Each one locks the row it is sending and skips rows that are already locked.
- **Five attempts at most.**
- **An unclear answer is never retried,** because the mail may have arrived and would then be sent twice.
- **Two queues follow these rules:** `core.mail_outbox` for mail from the system and `helpdesk.articles` for replies on
  tickets.
- **Outside a live environment nothing leaves the system:** "sent" there means written to a file. See
  [[Environments-and-Testing]].
