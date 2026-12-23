# Payments, reconciliation and bank statements (phase L3): implementation plan

> **For implementers:** one phase per branch and pull request from `origin/main`. L3a writes the ADR (next free
> number); the later phases extend it. Verify with the commands under *Verification* in the
> [ROADMAP](../../ROADMAP.md). This details phase L3 of the
> [accounting and warehouse plan](2026-12-20-accounting-and-warehouse.md). **Status:** L3a to L3g are built; the bank files are not yet
> tried with a real bank.
>
> Pull request 372 (merged) built a large part of L3a and of the payments of L3c in its own way (ADR 0135). Compare this
> plan with it before starting the next phase.

**Goal:** TradoCraft knows which invoices are open, partly paid or paid, because it knows the payments. Staff
import a bank statement, confirm the proposed matches, and pay suppliers with a file for the bank.

**Not in this plan:** a live connection to a bank (PSD2, EBICS, Isabel), direct debits, payment reminders with
costs or interest, card and online payments, cheques, blocking orders on a credit limit.

---

## 1. Starting point

| Needed | State today |
|---|---|
| Receivable and payable lines with partner, due date and document currency | Done for documents posted to the ledger ([ADR 0129](../../adr/0129-automatic-posting.md)) |
| Bank and cash journals with their account | Done, `BNK` and `CSH` of the setup |
| Entry posting in the caller's transaction, idempotent by source; reversal | Done, `accounting::post_entry` and `posting::reverse_entry` |
| Exchange rates | Done, `core::exchange_rates` |
| XML library, PDF and mail | `quick-xml`, Typst templates, the mail queue |
| Payment status | Supplier invoices only, set by hand (`mark-paid`). Customer invoices have none |

### Gaps found in the code

| Gap | Consequence | Fix |
|---|---|---|
| Automatic posting is **off by default**, and without it there is no receivable or payable line | Such a company has nothing to match payments with | L3 works only with the switch on. Otherwise the payment state is `not_tracked`, never a guess |
| Posted journal lines cannot be changed (trigger) | A residual cannot be a column on the line | A separate projection, `open_items` |
| `reconcilable` is also true for the bank account and for goods received not invoiced; an account's `subkind` can change after posting | "Every reconcilable line" is the wrong set | Open items follow the subkind `receivable` or `payable`, which is fixed once the account has posted lines and is required of the accounts mapped to those two roles |
| `POST /accounting/entries/{id}/reverse` knows nothing of payments | Reversing a paid invoice's entry would leave its payment matched to nothing | 409 `reconciled` until the match is undone |
| The invoice PDF shows no IBAN and no payment reference. The Peppol XML sends the invoice number as reference | Customers type what they like, so matching becomes guesswork | L3b, before the first real invoices go out |
| Suppliers have no bank account, and their invoices no field for the reference the supplier asks for | No payment file is possible | New in L3e |
| The ledger export takes every journal | A company whose accounting package also books the bank would get its payments twice | A switch per journal, *include in the export* |
| `scripts/envctl.d/anonymize.sql` does not touch the ledger or IBANs | Copies would carry private persons' names and accounts from statements | Clear statement contents and supplier IBANs in copies |
| `mark-paid` is used by the app, the web UI, the API client, a tutorial mission and two test suites | Removing it breaks them | All changed in the pull request that removes it (L3c) |

---

## 2. Decisions

1. **The bank line is the payment.** The ledger books a payment when the bank did, on its booking date. There is
   no "payments in transit" account. Who does not import statements registers the payment by hand; a statement
   line imported later is then linked to it and books nothing.
2. **Matching is between lines, in pairs.** A match takes an amount from one debit and one credit line of the same
   account and partner. That covers part payments, one payment for many invoices, and credit notes. Matches are
   never deleted, only marked undone, with who and when.
3. **The payment state is derived, never stored on the document:** `not_tracked`, `open`, `partly_paid`, `paid`,
   and for supplier invoices `in_payment` while they are in a payment run.
4. **Nothing is booked without a person's confirmation.** The import proposes; a button confirms all certain
   proposals at once. Automatic confirmation can follow when the proposals have proved right.
5. **No suspense account** (ADR 0123). A statement line that is not matched stays unbooked and visible. It can be
   booked to an account (bank costs), or to a partner as an advance that later invoices use up.
6. **A currency match closes in the document currency.** When a dollar invoice is paid into a euro account, the
   payment line is written in dollars at the rate the bank used. The difference in euros goes to exchange gain or
   loss in its own entry.
7. **Undo before correct.** A payment, invoice entry or dispute that touches a matched line is refused until the
   match is undone. Undoing also reverses the exchange difference it made.
8. **Paying suppliers needs two people:** one prepares, another approves. A new or changed supplier IBAN also
   needs a second person before it can be paid, because a false "our account has changed" mail is the usual fraud.
   A company with one user can switch this off; the switch is audited.
9. **TradoCraft makes the file, a person uploads it.** No bank credentials are stored.
10. **`paid`, `paid_at`, `payment_reference` and `mark-paid` go**, as ADR 0123 decided. **Breaking.**

---

## 3. Design

### Where it lives

`accounting` gets the open items, matches, payments, bank accounts and statements. It still reads no other
module's tables, so whatever it needs to propose a match (partner, amount, due date, payment reference) is on the
open item. `finance` keeps the documents, prepares payment runs (it may read suppliers) and names the partners. A
new crate, `bankfiles`, reads and writes the file formats: no database, like `einvoice`.

### Data (`accounting` unless noted)

| Table | Content |
|---|---|
| `open_items` | One row per receivable or payable line: account, partner, due date, payment reference, and the amount and residual in company and document currency. Written when an entry posts; can be rebuilt and checked, like the balances |
| `reconciliations`, `reconciliation_pairs` | Who, when, match date; debit line, credit line, amount in both currencies, the exchange entry, undone by and at |
| `payments` | Direction, partner, date, journal, amount, currency, its entry, `request_id` |
| `bank_accounts` | IBAN, BIC, currency, and its bank journal (one each) |
| `bank_statements`, `bank_statement_lines` | File hash, number, opening and closing balance; per line the dates, amount, bank reference, counterparty, reference, and what it became |
| `partner_ibans` | Accounts a partner paid from, learned from confirmed matches |
| `purchasing.supplier_bank_accounts` | IBAN, BIC, holder, confirmed by and at |
| `finance.payment_runs`, `payment_run_lines` | Status, bank account, date; per line the invoice, amount, and the IBAN and reference as they were |
| New columns | `customer_documents.payment_reference`, `supplier_invoices.remittance_reference`, `journals.exported` |

New posting roles: `exchange_gain`, `exchange_loss`, `payment_discount`, `payment_difference`. The migration adds
their accounts to companies that ran the setup, as it did for `opening_balance`; otherwise the switch would report
missing roles.

### What matches by itself

A credit note with its invoice, a withdrawn approval with that approval, and a reversal with its original, each as
far as they are still open. The rest of a credit note stays open as a credit for the customer. The migration does
the same for what is already posted.

### Payment reference on our invoices

Given at posting. A Belgian customer of a Belgian company gets the structured communication
`+++123/4567/89012+++`: year and sequence number, and a check number (remainder modulo 97, with 97 for 0). Everybody
else gets the ISO 11649 reference (`RF..`) made from the invoice number, as banks abroad do not know the Belgian form. It goes on the PDF with the IBAN, and as payment reference in the Peppol XML, so the customer's
program copies it. Invoices posted before keep their number as reference.

### Bank statements

1. Recognise the format; find the bank account by IBAN. An unknown IBAN is refused, naming it.
2. Check that opening balance plus lines gives the closing balance, else refuse the file. A gap with the previous
   statement is a warning, since files can arrive out of order.
3. Refuse a file or statement that was imported before.
4. Propose, best first:

| Found | Proposal |
|---|---|
| Our payment reference and the exact open amount | Certain |
| A payment run with the same total and message id | Certain, for the whole run |
| A payment already registered by hand: same amount, close date | Link, no booking |
| Our reference, another amount | Part payment, or the user explains the difference |
| An invoice number in free text, or a known IBAN, with a fitting amount or sum of invoices | Likely |
| Only the amount | Shown, never preselected |

A batch the bank books as one amount with details below it counts once. Differences are left open, or booked as
payment discount, payment difference or bank costs.

### Payment runs

`draft -> approved -> exported -> executed`, or `cancelled`.

- It proposes approved invoices due by a date, less open credit notes of the same supplier. An invoice is in one
  live run at a time, and cannot be disputed meanwhile.
- **Exporting makes the file once.** A second download gives the same bytes and message id, so the bank can
  recognise a double upload. Cancelling after export asks for confirmation that it was not uploaded.
- The statement line executes the run and books it. Without statements a person enters the date. Payments the bank
  rejected are taken out first, and their invoices are open again.
- Outside a live environment no file is made unless `ALLOW_PAYMENT_FILES_IN_NON_LIVE=1`: a copy of live data
  would otherwise yield a file the bank accepts.
- The file is SEPA only, in euros, `pain.001`. The version is a setting per bank account. No address is written,
  or a structured one if the bank asks.

### Permissions and screens

- New `payments.write` (register, import, match, prepare; roles `finance`, `accountant`) and `payments.approve`
  (approve runs and supplier IBANs, undo matches; `accountant`, `admin`). Reading is `accounting.read`.
- App, in five languages: *Bank* (statement on the left, proposals on the right, usable by keyboard), *Payments*,
  *Payment runs*, *Open items* per partner; a payment state with a filter on both invoice lists, and the payments
  on each invoice.
- The web UI shows the state only and loses its *mark paid* button.

---

## 4. Phases

| Phase | Content | Size | Done when |
|---|---|---|---|
| **L3a** | ADR; `open_items` with migration, check and rebuild; matching, undo, exchange differences, new roles; automatic matches; the reversal guard | L | Open items add up to the receivable and payable accounts after any mix of postings, matches and undos |
| **L3b** (done) | Payment reference and IBAN on the invoice PDF and in the Peppol XML | S | The official e-invoice rules still pass; the reference is on both |
| **L3c** | Payments by hand with discount and difference; payment state on both invoice lists; `mark-paid` removed everywhere; the export switch per journal | L | A user can register a payment and see the invoice paid |
| **L3d** (built, [ADR 0139](../../adr/0139-bank-statements.md)) | `bankfiles` with CAMT.053 and CODA; import, proposals, the *Bank* screen | L | A month of real statements is processed without a correcting entry |
| **L3e** (built; the file is not yet tried with a bank) | Supplier IBANs with confirmation, `pain.001`, payment runs | L | The bank accepts a test file, and its statement closes the run |
| **L3f** (built) | Supplier credit notes: register, match with the invoice, post, use in a run | M | A credit note lowers what is paid |
| **L3g** (built, [ADR 0140](../../adr/0140-aged-balances-statements-and-revaluation.md)) | Aged receivables and payables as of any date, customer statements as PDF and by mail, revaluation of open items in foreign currency | M | The aged totals equal the trial balance on the same date |

**Order:** L3a, L3c, L3d, L3e, L3f, L3g. **L3b depends on nothing and should go first**: an invoice that has been
sent cannot get a reference later. After L3c the phase is already useful without any bank file.

### Tests

- **Property tests:** random postings, part payments, credits, currencies and undos. Residuals never pass zero;
  open items equal the ledger account per partner; a rebuild gives the same rows.
- **Two people at once:** two matches on one invoice, a match against a dispute, a double import, a double click on
  export. Lines are locked in id order.
- **Money:** a dollar invoice paid in parts at different rates closes at exactly zero in both currencies.
- **Files:** statements from each bank in use, made anonymous; broken balances, a batch with details, several
  accounts in one file, accents, an empty statement. `pain.001` is checked against the official schema in CI.
- **Isolation:** another company's bank accounts, statements and files cannot be read.
- **End to end:** post an invoice, import a statement that pays it, see it paid; pay a supplier and close the run.

---

## 5. Not verified

The standards at `febelfin.be` could not be opened from the development environment. Before L3b, L3d and L3e, check
against the documents themselves:

- **CODA:** the record layout. Version 2.7 is the newest one found (July 2025). The reader of L3d follows
  independent open readers and reads their sample files; it was not compared with the standard itself, because the
  site refuses the download (403).
- **CAMT.053 and `pain.001`:** which versions the company's bank supplies and accepts.
- **Addresses:** sources disagree whether unstructured addresses end in November 2026 or 2027. The plan avoids the
  question by not writing one.
- **Structured communication:** how it is written in `pain.001`, CAMT.053 and Peppol XML.
- **Verification of Payee:** the bank compares name and IBAN. For files a company can reportedly opt out.

## 6. Open questions

| Question | Who | Proposed answer |
|---|---|---|
| Which banks, and which statement format do they deliver? A few real files are needed for L3d | Owner | CODA and CAMT.053, CODA first if both |
| Does the accounting package keep booking the bank while TradoCraft runs beside it? | Accountant | Yes; leave the bank journal out of the export |
| Is it still true that nobody uses `paid` in a live installation (ADR 0123)? Old `paid` invoices become `approved`, with date and reference only in the audit trail | Owner | Yes |
| Who prepares and who approves supplier payments? | Owner | Finance prepares, the accountant approves |
| How is VAT treated when a customer takes a payment discount? | Accountant | Until answered, the discount is booked without a VAT correction |
| How large a difference may be written off without asking? | Accountant | None by default, a limit per company |
