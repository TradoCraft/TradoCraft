# ADR 0162: Calling goods back

Status: accepted (last part of phase WH5 implemented)

## Context
The trace of a lot or serial number ([ADR 0161](0161-trace.md)) names the customers who received it. When goods have to come back, somebody
has to reach every one of them, know what each received, and be able to show that nobody was forgotten. The mail merge
([ADR 0098](0098-document-library-and-mail-merge.md)) writes to customers in their own language, but always to all of them, only with a PDF,
and never to who unsubscribed ([ADR 0099](0099-mail-merge-opt-out-and-unsubscribe.md)).

## Decision
1. **A recall is a record** (`inventory.recalls`, number `RCL-year-00001`) of one lot or one serial unit, with a reason. The trace is read,
   but the list of customers is kept: what was agreed with each has to stay, also when the goods move on. There is one open recall per lot or unit.
2. **The customers** (`inventory.recall_customers`) come from the trace, with what each received: product, lot or serial number, quantity,
   delivery note or order, and date. **Look for customers again** follows the goods once more and adds who received some since. Customers
   the trace cannot find are added by hand. Nobody is taken off the list; who needs nothing is marked as dealt with, with a note.
3. **It is over when everybody was dealt with.** A recall with a customer who is waiting, or whom the trace finds and the list does not have,
   cannot be closed. A closed recall does not change; it can be opened again.
4. **What may be missing is said**, as on the trace: goods in products without lots, goods that went out without a customer, too many to follow.
5. **Who starts a recall sees the whole list of customers**, so the trace behind it leaves no customer out. Numbers of delivery notes
   and orders are only shown to who may read those documents, also in the text of the mail. Reading needs `inventory.read` and
   `customers.read`, changing `inventory.write` and `customers.read`.
6. **The mail merge writes to the recall.** With `recall_id` its endpoints use a draft of its own per recall, and the customers of that recall who
   were not dealt with. The rest stays: a message per language, a preview, a confirmation that refuses when something changed, and the right
   `mail_merge.send`. It also needs `inventory.read`. `{{goods}}` in the message lists what that customer received. The PDF is optional.
7. **A recall is no mailing.** It goes to customers who unsubscribed, who are not active or have no commercial terms, carries no unsubscribe link
   (so the company needs no portal address), and is not stopped when somebody unsubscribes. Two customers with one address each get their mail. The page says that only the recall may be written about; the software cannot check that.
8. **The recall shows the last mail per customer**: queued, sent or failed, with the error. Its history has what every colleague sent about it.
   Marking a customer as dealt with stops mail to them that is still queued.
9. **The lot is not blocked by it.** That is a decision of its own ([ADR 0160](0160-lot-quality.md)); the recall warns while the lot is still available.

## Consequences
* A recall is of one lot or unit. Several bad lots are several recalls, and a customer with goods of two of them gets two mails.
* A sent mail does not mean the customer is dealt with: somebody has to say so.
* Goods that come back are booked as a return; the recall does not count them.
* The recall is in the app and in the Leptos web UI, with the mail to its customers.
