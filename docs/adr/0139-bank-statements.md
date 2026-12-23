# 0139 — Bank statements

**Status:** Accepted (implemented; not yet tried with statements of the company's own banks). Phase L3d of the
[payments and bank plan](../superpowers/plans/2026-12-22-payments-and-bank.md). Builds on
[ADR 0135](0135-reconciliation-and-payments.md).

**Context.** Payments are registered by hand on the Open items screen. The bank already has all of them, with the
payment reference that TradoCraft prints on its invoices. Belgian banks deliver statements as CODA (the Belgian text
format) or CAMT.053 (ISO 20022 XML).

## Decision

1. **Reading is a crate without I/O.** `tradocraft-bankfiles` turns the bytes of a file into statements with signed
   movements, whatever the format, and recognises the format from the content. A file is refused as a whole when it is
   damaged, or when the movements do not lead from the opening to the closing balance. So is a CODA file whose last
   trailer says that another statement follows, and an upload with more than one CAMT document, because a part of
   it would be missed. The totals in a CODA trailer are of the movements with detail number 0000; totals of every
   movement are accepted too, because banks differ. Whether another detail number is a movement of its own or a
   detail then follows from the closing balance.

2. **Bank accounts.** `finance.bank_accounts` ties an IBAN with its currency to one bank journal, whose default
   account is the bank in the ledger. A file with an account that is not known is refused, and the message names it.
   A journal belongs to one bank account.

3. **Tables in `finance`, not in `accounting`** as the plan said. Matching needs customers, suppliers and their
   documents, which the `accounting` module does not know (ADR 0127).

4. **A statement is imported once.** Its fingerprint is made of the account, its number, the closing date, both
   balances, and the date, amount and bank reference of every movement. Two statements of one day with the same
   balances are therefore two statements. A statement that does not start with the closing balance of the one before
   is imported with a warning (`gap`); that holds for statements of one day too.
   A statement that repeats another one of the account (a month after its days, or the same one in the other format
   or under another number) is imported too, and its movements are compared with those that are here already. A
   movement of the same day and amount is marked a `duplicate`, one for one, and leaves nothing to do, when
   the bank reference is the same, when who paid and why are the same, or when there are as many earlier ones as
   there are movements. A person can still book it. In any other case, and when the other party has another account,
   nobody knows which one is new: the movement stays open with `possible_duplicate_date`, is never certain,
   and a person books it or says that it is the same payment. What they say is used for the others.

5. **Nothing is booked without a person.** Each open movement gets at most one proposal:

   | Reason | Confidence |
   |---|---|
   | Our payment reference, and exactly the amount that is open | certain |
   | A batch in which every detail is so | certain |
   | A payment of an exported payment run of the account, with its total, whose number the bank gives back | certain |
   | The only exported payment run of the account with the total of a payment | likely |
   | A payment registered by hand with the same amount, near the date | likely, to be linked |
   | Our reference with another amount | likely |
   | An invoice number in the text | likely |
   | An account that was matched with this partner before, and the amount of an open item | likely |

   One action confirms all certain proposals of a statement. The request names the movements and items that were
   on the screen; when one of them changed since, nothing is booked. Undoing names the entry, and saying that a
   payment is the same names the other movement, for the same reason. A payment of the same amount that was registered by hand
   for the partner takes away the certainty, because it would be booked twice.
   A payment in euros of items in another currency settles all of them when it is within 5% of their worth at the
   rate of the day of the movement, and otherwise what the payment is worth. A batch that needs more lines than an entry can have
   is not certain.

6. **Booking.** A movement is split into parts that add up to it: a partner with the items it settles (with a
   discount, or with an amount in the currency of the items), or an account, with the analytic
   accounts it needs. It makes one posted entry with source
   kind `bank_statement_line`, and the partner lines are reconciled at once, with exchange differences as in
   ADR 0135. A part without items stays open for the partner.

7. **Linking.** A payment that was registered by hand is linked to its movement instead of booked again. A line of the
   ledger is linked to one movement.

8. **Undo.** Undoing a booked movement undoes the reconciliations of its entry and reverses it; undoing a link leaves
   the payment alone. A movement whose entry was reversed elsewhere is open again, and booked again when that reversal is reversed. A statement can be deleted while
   none of its movements is booked or linked.

9. **Permissions.** Reading needs `accounting.read`, importing and booking `accounting.post`, bank accounts
   `accounting.admin`. The plan's separate `payments.write` and `payments.approve` guard the payment runs (L3e), where
   preparing and approving are the work of different people; booking a run from a statement is booking.

10. **Screen.** A **Bank** segment in Accounting lists the statements with what is left to do. A statement shows its
    movements with their proposals, to confirm, match or undo.

11. **Payment runs** (ADR 0135, decision 14). The CAMT reader keeps the id of a batch the company sent (the payment
    information id, or else the message id) as the movement's `batch_reference`; CODA has none. A payment run is
    proposed before the items, as its batch settles many of them; booking it executes the run, whose own entry
    (source kind `payment_run`) the movement is then linked to, and undoing the movement takes the run back to
    exported.

## Consequences

* The file itself is not kept: the statement and its movements are, with the counterparty and the communication.
* An upload carries the raw bytes, up to 10 MB. The generated Dart client wants a file on disk, which a browser does not give, so the app calls the
  endpoint itself, as it does for attachments.
* Rules that always book a kind of movement (bank costs) are not built; the account is picked each time.
