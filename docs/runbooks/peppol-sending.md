# Runbook: sending invoices over Peppol

See [ADR 0134](../adr/0134-sending-electronic-invoices.md). TradoCraft hands posted invoices and credit notes
to an access point (Recommand), which puts them on the Peppol network. The background worker does this, so it
must be running.

## 1. Try it with a test account

Do this in a test environment ([runbook](test-environments.md)) before anything else. The adapter has not been
used against the real service yet.

1. Make an account at Recommand with a **playground** (its test account), add your company, and create an API
   key that may read companies and send and read documents.
2. Give the worker of the test environment the key, and only the worker. A process gets the variables of the shell it
   is started from, so start the API first, in a new shell that does not have these variables. With `envctl`:

   ```bash
   scripts/envctl stop <name>
   scripts/envctl start <name>
   ```

   Then set the variables and start the worker. The name (`PEPPOL`) is free; the company id is in the address
   of your company in the app or in `core.companies`.

   ```bash
   export EINVOICE_SECRET_PEPPOL='<key>:<secret>'
   export EINVOICE_BIND_PEPPOL='<company id>:app.recommand.eu'
   export ALLOW_EINVOICES_IN_NON_LIVE=1
   scripts/envctl start <name> --worker
   ```

   Close that shell afterwards. A worker reads the variables only when it starts, and `envctl` does not take them from
   its configuration file. With Docker Compose, add them to the `environment` of the `worker` service only; in `.env`
   alone they do not reach it.

3. In the app: **Finance > E-invoicing > Connection to Peppol**. Fill in the company id at Recommand and the name
   `PEPPOL`, switch on **This is a test account** and **Connection is on**, and save.
4. Wait a minute and open the page again. It must say that the account works.
5. Post an invoice, open it and click **Send over Peppol**. Do the same with a credit note, an invoice with reverse
   charge and one in another currency if you use those.
6. Compare each document at Recommand with the PDF, and its XML with the XML you download in TradoCraft: they must
   be the same.
7. Ask Recommand how long an `Idempotency-Key` is kept. TradoCraft counts on at least one hour.

## 2. Go live

1. **Stop sending these invoices from your accounting program.** Otherwise customers get them twice.
2. Check **Finance > E-invoicing**: switch on **Refuse to post an invoice that cannot become an electronic invoice**.
3. The company must be allowed to post in live: `CUSTOMER_BILLING_LIVE_COMPANIES` of the API. Add it only once the
   handoff of its invoices to accounting works too ([ADR 0097](../adr/0097-customer-billing-and-rebates.md)).
4. Set `EINVOICE_SECRET_…` and `EINVOICE_BIND_…` for the live worker with a key of the **real** account, restart it, and
   save the connection with **This is a test account** off.
5. Send a few invoices by hand to customers you know, and ask them what they received.
6. Only then switch on **Send an invoice as soon as it is posted**.

## 3. When something goes wrong

**Finance > Customer invoices > Needs attention** lists every invoice that waits for a person. Administrators also get
a mail when an invoice failed, did not arrive, or is not known to be sent for a day. Every attempt is reported once, so
sending an invoice again that then fails is reported again. Problems found at the same time share one mail, which
names the first 50. There is **no mail** about invoices that were never sent, wait in the queue, or are on their way
for days, so look at the filter regularly.

| What it says | What to do |
|---|---|
| Not sent | Open it. Fix what is missing, then **Send over Peppol**, or record another delivery |
| Sending failed, customer cannot receive this over Peppol | Check the Peppol address of the customer. If they are not on Peppol, send the invoice another way and click **Record another delivery** |
| Sending failed, other reason | Fix what the message names and click **Send again**. If amounts or parties on the invoice are wrong, make a credit note instead |
| Did not arrive | The same: the access point tried and gave up |
| Not known whether it was sent | See below |
| Waiting to be sent, for over an hour | Look at the connection on the settings page and at the worker's log |

### Not known whether it was sent

The access point gave no clear answer. TradoCraft looks for the invoice at the provider for a day and settles most
cases by itself. If it stays:

1. Look for the invoice number at Recommand, under sent documents. If in doubt, ask the customer.
2. Choose by what you found:
   - Delivered according to Recommand, or the customer has it: **It arrived**.
   - At Recommand, but not delivered yet or failed there: **Check now**. TradoCraft finds it and follows it further.
   - Not there, and the customer does not have it: **It was not sent**, then **Send again**.

Never choose **It was not sent** as a guess: the customer can then get the invoice twice.

### The account does not work

The settings page shows the reason. Nothing is lost: invoices wait in the queue.

| Message | Cause |
|---|---|
| the worker has no `EINVOICE_SECRET_…` variable, or `EINVOICE_BIND_…` does not allow … | The variable is missing, the company id is wrong, or the server after the colon is not `app.recommand.eu` |
| … (status 401) or (status 403) | The key is wrong, withdrawn, or may not do this |
| the company at Recommand is … | The company id at Recommand belongs to another company. A Peppol address that is not your enterprise or VAT number, such as a GLN or a foreign VAT number, must be registered for the company there |
| this is a real account … / this is a test account … | The key is of the wrong kind: test environments use a playground, live uses a real account |

The worker checks again every five minutes, and right after the connection is saved.

An invoice keeps the Peppol address of your company from when it was made. If you changed that address since, and the
old one is not registered at Recommand, the invoice fails with a message about the address of the sender. **Send
again** makes it anew with the present address.

### Stop sending at once

Switch off **Connection is on** and save. An invoice that is being sent at that moment still goes out. Queued
invoices stay in the queue, and go out when the connection is switched on again; click **Do not send** on those that
must not.

### After restoring a backup

Invoices sent after the backup was made can be in the queue again. TradoCraft looks up everything that waited for
over an hour before it sends it. To be sure, start the restored system without the worker, switch the connection off,
and compare the queue with the list at Recommand first. Invoices **posted** after the backup are gone from TradoCraft
although customers have them, and their numbers would be given out again. Post nothing until your administrator and
your accountant have settled how to register them and where the numbering continues.
