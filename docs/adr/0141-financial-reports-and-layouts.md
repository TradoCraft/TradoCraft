# 0141 — Financial reports and report layouts

**Status:** Accepted (implemented). First part of phase L6 of the
[accounting and warehouse plan](../superpowers/plans/2026-12-20-accounting-and-warehouse.md). Builds on
[ADR 0123](0123-accounting-ledger.md).

**Context.** The ledger had a trial balance and the ledger of one account. An owner wants to see the result and the
balance sheet. An accountant wants to compare them with last year, see what is behind a number, check the VAT
return, and take the general ledger and journals along as a file. Which lines a profit and loss account or a balance
sheet has differs by country, so they cannot be fixed in the code.

## Decision

1. **A layout is data.** `accounting.report_layouts` holds per company an ordered list of lines for a profit and loss
   account or a balance sheet. A line is a heading, a group of accounts (chosen by a range of codes, kind and
   subkind), or a total that adds and subtracts earlier lines. Labels have translations. A total can only use
   earlier lines, so a layout can always be added up. Changes need `accounting.admin` and are audited.

2. **The generic layouts are in the code**, because they need no setup and improve with an update. They go by the kind
   of the accounts, so they work with any chart; the cost of sales and the revenue also go by the codes of the
   generic chart. A company or a localisation pack adds its own layout and makes it the default.

3. **Nothing is left out silently.** An account counts once, on the first line that matches. An account with an amount
   that no line takes is listed under the report, and the report gives the result of the ledger next to that of the
   layout.

4. **The balance sheet balances before the year is closed.** Closing a year is phase L8. Until then the income and
   expense accounts keep their balance, so the sheet has a line for the result of the year and one for the results of
   earlier years that no entry has moved to equity. Both become zero for a year that is closed. The profit and loss
   account leaves out the entries of closing journals, so a closed year still shows its result.

5. **Reports are of whole periods**, from the balance projections. Next to the periods asked, a report shows the same
   periods of the previous fiscal year, as many periods just before, or a column per period. A profit and loss
   account can also have a column per value of an analytic dimension, with one for what has no value, or be of one
   value only. A balance sheet cannot: its accounts carry no analytic values as a rule, so it would not balance.

6. **VAT by grid** adds up the posted lines per tag of the VAT mappings, as debit, credit and balance. It does not
   compute the return: which sign and sum a box of the return has is for the localisation pack (L8). What is on a VAT
   account without a tag is listed apart, with its lines.

7. **One table per report for every format.** PDF, CSV and Excel are written from the same rows. The PDF uses the
   template `financial_report.typ`, which a company can replace ([ADR 0116](0116-company-document-templates.md)). The
   general ledger and the journals exist only as files. A PDF with more columns than fit on a page continues on the
   next, with the account names again. It has at most 5,000 rows, a spreadsheet 200,000; a longer report is refused,
   not cut off. A CSV or Excel file has no title, so the headings of its amounts name the analytic value a report is
   limited to.

8. **Negative numbers in CSV files are numbers.** The protection of [ADR 0029](0029-csv-export-import.md) put an
   apostrophe before every value that starts with a minus sign, which made negative amounts text in a spreadsheet.
   Exports that know a cell is a number no longer do that. Text is still protected, headings made of codes and
   names too, and files made earlier can still be imported.

## Consequences

* A layout is added or changed through the API (`/accounting/report-layouts`). The app chooses between layouts but has
  no editor for them yet.
* The tags on posted lines are those of the VAT mapping at the time of posting. Filling in the grids later does not
  change earlier entries.
* Not built yet, for the second part of L6: the reports in the report builder ([ADR 0042](0042-report-builder.md))
  and in the scheduled mails ([ADR 0065](0065-scheduled-report-mails.md)), and the cash flow statement.
