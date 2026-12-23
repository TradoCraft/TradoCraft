// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/account.dart';
import '../models/account_input.dart';
import '../models/account_ledger.dart';
import '../models/account_mapping.dart';
import '../models/account_mapping_input.dart';
import '../models/accounting_settings.dart';
import '../models/accounting_settings_input.dart';
import '../models/analytic_account.dart';
import '../models/analytic_account_input.dart';
import '../models/analytic_balance.dart';
import '../models/analytic_dimension.dart';
import '../models/analytic_dimension_input.dart';
import '../models/analytic_requirement.dart';
import '../models/analytic_requirement_input.dart';
import '../models/backfill_input.dart';
import '../models/backfill_report.dart';
import '../models/bank_account.dart';
import '../models/bank_account_input.dart';
import '../models/book_line_input.dart';
import '../models/confirm_result.dart';
import '../models/entry_list.dart';
import '../models/export_input.dart';
import '../models/fiscal_period.dart';
import '../models/fiscal_year.dart';
import '../models/fiscal_year_input.dart';
import '../models/import_input.dart';
import '../models/import_result.dart';
import '../models/journal.dart';
import '../models/journal_entry.dart';
import '../models/journal_entry_input.dart';
import '../models/journal_input.dart';
import '../models/ledger_export.dart';
import '../models/ledger_integrity.dart';
import '../models/ledger_rebuilt.dart';
import '../models/line_suggestions.dart';
import '../models/open_item.dart';
import '../models/payment.dart';
import '../models/payment_input.dart';
import '../models/pending_export.dart';
import '../models/post_input.dart';
import '../models/posting_role.dart';
import '../models/reconcile_input.dart';
import '../models/reconciliation.dart';
import '../models/reverse_entry_input.dart';
import '../models/setup_result.dart';
import '../models/statement_detail.dart';
import '../models/statement_line.dart';
import '../models/statement_page.dart';
import '../models/tax_mapping.dart';
import '../models/tax_mapping_input.dart';
import '../models/trial_balance.dart';

part 'accounting_client.g.dart';

@RestApi()
abstract class AccountingClient {
  factory AccountingClient(Dio dio, {String? baseUrl}) = _AccountingClient;

  @GET('/api/v1/accounting/account-mappings')
  Future<List<AccountMapping>> listMappings();

  /// Maps a role to an account, for the company or one product family or product (audited).
  @POST('/api/v1/accounting/account-mappings')
  Future<AccountMapping> createMapping({
    @Body() required AccountMappingInput body,
  });

  /// Changes the account of a mapping (audited). Its role and scope are fixed.
  @PUT('/api/v1/accounting/account-mappings/{id}')
  Future<AccountMapping> updateMapping({
    @Path('id') required String id,
    @Body() required AccountMappingInput body,
  });

  /// Removes a mapping (audited). A company mapping cannot be removed while automatic posting is.
  /// on, because every document would then fail to post.
  ///
  /// [version] - The version that was read.
  @DELETE('/api/v1/accounting/account-mappings/{id}')
  Future<void> deleteMapping({
    @Path('id') required String id,
    @Query('version') int? version,
  });

  /// The chart of accounts, by code.
  ///
  /// [q] - Code or name contains this.
  ///
  /// [active] - Only active (true) or inactive (false) accounts.
  @GET('/api/v1/accounting/accounts')
  Future<List<Account>> listAccounts({
    @Query('q') String? q,
    @Query('kind') String? kind,
    @Query('active') bool? active,
  });

  /// Adds an account to the chart (audited).
  @POST('/api/v1/accounting/accounts')
  Future<Account> createAccount({
    @Body() required AccountInput body,
  });

  @GET('/api/v1/accounting/accounts/{id}')
  Future<Account> getAccount({
    @Path('id') required String id,
  });

  /// Changes an account (audited). The code and kind of an account with posted lines are fixed.
  @PUT('/api/v1/accounting/accounts/{id}')
  Future<Account> updateAccount({
    @Path('id') required String id,
    @Body() required AccountInput body,
  });

  /// The posted lines of an account in date order, with the running balance.
  ///
  /// [partnerId] - Only the lines of this partner.
  @GET('/api/v1/accounting/accounts/{id}/ledger')
  Future<AccountLedger> accountLedger({
    @Path('id') required String id,
    @Query('from') DateTime? from,
    @Query('to') DateTime? to,
    @Query('partner_id') String? partnerId,
  });

  @GET('/api/v1/accounting/analytic-accounts')
  Future<List<AnalyticAccount>> listAnalyticAccounts({
    @Query('dimension_id') String? dimensionId,
    @Query('active') bool? active,
  });

  /// Adds a value to a dimension (audited).
  @POST('/api/v1/accounting/analytic-accounts')
  Future<AnalyticAccount> createAnalyticAccount({
    @Body() required AnalyticAccountInput body,
  });

  /// Changes an analytic account's code, name or active flag (audited).
  @PUT('/api/v1/accounting/analytic-accounts/{id}')
  Future<AnalyticAccount> updateAnalyticAccount({
    @Path('id') required String id,
    @Body() required AnalyticAccountInput body,
  });

  /// Debits and credits per value of one analytic dimension and account, over the periods.
  ///
  /// [dimensionId] - The dimension to report on.
  ///
  /// [fiscalYearId] - Default: the fiscal year that holds today.
  @GET('/api/v1/accounting/analytic-balances')
  Future<AnalyticBalance> analyticBalance({
    @Query('dimension_id') required String dimensionId,
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
  });

  @GET('/api/v1/accounting/analytic-dimensions')
  Future<List<AnalyticDimension>> listDimensions();

  /// Adds a dimension (audited).
  @POST('/api/v1/accounting/analytic-dimensions')
  Future<AnalyticDimension> createDimension({
    @Body() required AnalyticDimensionInput body,
  });

  /// Renames or (de)activates a dimension (audited). An inactive dimension is no longer required.
  @PUT('/api/v1/accounting/analytic-dimensions/{id}')
  Future<AnalyticDimension> updateDimension({
    @Path('id') required String id,
    @Body() required AnalyticDimensionInput body,
  });

  @GET('/api/v1/accounting/analytic-requirements')
  Future<List<AnalyticRequirement>> listRequirements();

  /// Requires a dimension on an account, or on every account of a kind (audited). Entries posted.
  /// before keep what they had.
  @POST('/api/v1/accounting/analytic-requirements')
  Future<AnalyticRequirement> createRequirement({
    @Body() required AnalyticRequirementInput body,
  });

  /// Drops a requirement (audited).
  @DELETE('/api/v1/accounting/analytic-requirements/{id}')
  Future<void> deleteRequirement({
    @Path('id') required String id,
  });

  /// Posts the documents booked while automatic posting was off (ADR 0129).
  ///
  /// Needs `accounting.admin` and automatic posting on.
  /// All or nothing: a document that cannot be posted fails the whole run with an error naming it.
  @POST('/api/v1/accounting/backfill')
  Future<BackfillReport> backfill({
    @Body() required BackfillInput body,
  });

  /// The company's bank accounts.
  @GET('/api/v1/accounting/bank-accounts')
  Future<List<BankAccount>> listBankAccounts();

  /// Records a bank account of the company with its bank journal.
  @POST('/api/v1/accounting/bank-accounts')
  Future<BankAccount> createBankAccount({
    @Body() required BankAccountInput body,
  });

  /// Changes a bank account. Once it has statements, only its BIC changes.
  ///
  /// [id] - Bank account ID.
  @PUT('/api/v1/accounting/bank-accounts/{id}')
  Future<BankAccount> updateBankAccount({
    @Path('id') required String id,
    @Body() required BankAccountInput body,
  });

  /// Deletes a bank account that has no statements.
  ///
  /// [id] - Bank account ID.
  @DELETE('/api/v1/accounting/bank-accounts/{id}')
  Future<void> deleteBankAccount({
    @Path('id') required String id,
  });

  /// Books a movement against a partner's open items or another account.
  ///
  /// [id] - Bank statement line ID.
  @POST('/api/v1/accounting/bank-statement-lines/{id}/reconcile')
  Future<StatementLine> reconcileLine({
    @Path('id') required String id,
    @Body() required BookLineInput body,
  });

  /// Open items that a movement may settle (those its reference names, its amount equals or its.
  /// counterparty's name recalls, best first), and payments registered by hand it may be.
  ///
  /// [id] - Bank statement line ID.
  @GET('/api/v1/accounting/bank-statement-lines/{id}/suggestions')
  Future<LineSuggestions> lineSuggestions({
    @Path('id') required String id,
  });

  /// Undoes the booking of a movement.
  ///
  /// [id] - Bank statement line ID.
  @POST('/api/v1/accounting/bank-statement-lines/{id}/undo')
  Future<StatementLine> undoLine({
    @Path('id') required String id,
  });

  /// The statements of a journal (or all), newest first.
  @GET('/api/v1/accounting/bank-statements')
  Future<StatementPage> listStatements({
    @Query('journal_id') String? journalId,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Imports the statements of a CAMT.053 or CODA file, each into the bank journal of the bank.
  /// account its IBAN names.
  @POST('/api/v1/accounting/bank-statements')
  Future<ImportResult> importStatements({
    @Body() required ImportInput body,
  });

  /// A statement with its movements.
  ///
  /// [id] - Bank statement ID.
  @GET('/api/v1/accounting/bank-statements/{id}')
  Future<StatementDetail> getStatement({
    @Path('id') required String id,
  });

  /// Deletes a statement none of whose movements is booked.
  ///
  /// [id] - Bank statement ID.
  @DELETE('/api/v1/accounting/bank-statements/{id}')
  Future<void> deleteStatement({
    @Path('id') required String id,
  });

  /// Books every open movement of a statement against its certain proposal: the only open item.
  /// that both its reference and its amount point at.
  ///
  /// [id] - Bank statement ID.
  @POST('/api/v1/accounting/bank-statements/{id}/confirm')
  Future<ConfirmResult> confirmStatement({
    @Path('id') required String id,
  });

  /// Entries, newest first.
  ///
  /// [journalId] - One or more journal ids, comma separated.
  ///
  /// [status] - draft | posted, or both comma separated.
  ///
  /// [accountId] - Only entries with a line on this account.
  ///
  /// [q] - Number, reference or memo contains this.
  @GET('/api/v1/accounting/entries')
  Future<EntryList> listEntries({
    @Query('journal_id') String? journalId,
    @Query('status') String? status,
    @Query('from') DateTime? from,
    @Query('to') DateTime? to,
    @Query('account_id') String? accountId,
    @Query('source_type') String? sourceType,
    @Query('source_id') String? sourceId,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Writes a draft entry. It need not balance until it is posted.
  @POST('/api/v1/accounting/entries')
  Future<JournalEntry> createEntry({
    @Body() required JournalEntryInput body,
  });

  @GET('/api/v1/accounting/entries/{id}')
  Future<JournalEntry> getEntry({
    @Path('id') required String id,
  });

  /// Replaces a draft's header and lines.
  @PUT('/api/v1/accounting/entries/{id}')
  Future<JournalEntry> updateEntry({
    @Path('id') required String id,
    @Body() required JournalEntryInput body,
  });

  /// Deletes a draft. A posted entry cannot be deleted.
  @DELETE('/api/v1/accounting/entries/{id}')
  Future<void> deleteEntry({
    @Path('id') required String id,
    @Query('version') int? version,
  });

  /// Posts a draft: it must balance, use active accounts, carry the required dimensions and fall.
  /// in an open period after the lock date. It is numbered and can no longer change.
  @POST('/api/v1/accounting/entries/{id}/post')
  Future<JournalEntry> postEntry({
    @Path('id') required String id,
    @Body() required PostInput body,
  });

  /// Reverses a posted entry with a new posted entry that swaps its debits and credits.
  @POST('/api/v1/accounting/entries/{id}/reverse')
  Future<JournalEntry> reverseEntry({
    @Path('id') required String id,
    @Body() required ReverseEntryInput body,
  });

  /// The exports made, newest first.
  @GET('/api/v1/accounting/exports')
  Future<List<LedgerExport>> listExports();

  /// Exports the posted entries not exported yet, as CSV or XML (ADR 0129).
  ///
  /// Needs `accounting.post`. Refused with 422 when no entry is left to export.
  @POST('/api/v1/accounting/exports')
  Future<LedgerExport> createExport({
    @Body() required ExportInput body,
  });

  /// What an export with these filters would take: the posted entries not exported yet.
  ///
  /// [journalId] - One or more journal ids, comma separated (none: every journal).
  @GET('/api/v1/accounting/exports/pending')
  Future<PendingExport> pending({
    @Query('from') DateTime? from,
    @Query('to') DateTime? to,
    @Query('journal_id') String? journalId,
  });

  /// The file of an export, as it was made.
  @GET('/api/v1/accounting/exports/{id}/file')
  Future<void> exportFile({
    @Path('id') required String id,
  });

  /// The fiscal years with their periods, newest first.
  @GET('/api/v1/accounting/fiscal-years')
  Future<List<FiscalYear>> listYears();

  /// Opens a fiscal year with monthly periods (audited). Years cannot overlap.
  @POST('/api/v1/accounting/fiscal-years')
  Future<FiscalYear> createYear({
    @Body() required FiscalYearInput body,
  });

  /// Compares the balance projections with the posted lines, and lists posted entries that do not.
  /// balance (there should never be any).
  @GET('/api/v1/accounting/integrity')
  Future<LedgerIntegrity> integrity();

  @GET('/api/v1/accounting/journals')
  Future<List<Journal>> listJournals();

  /// Adds a journal (audited).
  @POST('/api/v1/accounting/journals')
  Future<Journal> createJournal({
    @Body() required JournalInput body,
  });

  /// Changes a journal's name, kind, default account or active flag (audited). The kind of a.
  /// journal with entries is fixed.
  @PUT('/api/v1/accounting/journals/{id}')
  Future<Journal> updateJournal({
    @Path('id') required String id,
    @Body() required JournalInput body,
  });

  /// The lines of reconcilable accounts that are still open, the oldest due first.
  ///
  /// [partnerType] - customer | supplier.
  @GET('/api/v1/accounting/open-items')
  Future<List<OpenItem>> openItems({
    @Query('partner_type') String? partnerType,
    @Query('partner_id') String? partnerId,
    @Query('account_id') String? accountId,
  });

  /// Registers a customer receipt or a supplier payment in a bank or cash journal and reconciles.
  /// it with the open items it settles.
  @POST('/api/v1/accounting/payments')
  Future<Payment> registerPayment({
    @Body() required PaymentInput body,
  });

  /// Closes an open period: nothing more can be posted into it until it is reopened.
  @POST('/api/v1/accounting/periods/{id}/close')
  Future<FiscalPeriod> closePeriod({
    @Path('id') required String id,
  });

  /// Locks a closed period for good.
  @POST('/api/v1/accounting/periods/{id}/lock')
  Future<FiscalPeriod> lockPeriod({
    @Path('id') required String id,
  });

  /// Reopens a closed period (audited). A locked period stays locked.
  @POST('/api/v1/accounting/periods/{id}/reopen')
  Future<FiscalPeriod> reopenPeriod({
    @Path('id') required String id,
  });

  /// The posting roles and what each is for.
  @GET('/api/v1/accounting/posting-roles')
  Future<List<PostingRole>> listRoles();

  /// Rebuilds the balance projections from the posted lines (audited).
  @POST('/api/v1/accounting/rebuild')
  Future<LedgerRebuilt> rebuildRoute();

  /// The reconciliations that took a line.
  ///
  /// [lineId] - The reconciliations that took this line.
  @GET('/api/v1/accounting/reconciliations')
  Future<List<Reconciliation>> listReconciliations({
    @Query('line_id') required String lineId,
  });

  /// Reconciles lines of one reconcilable account and one partner.
  @POST('/api/v1/accounting/reconciliations')
  Future<Reconciliation> createReconciliation({
    @Body() required ReconcileInput body,
  });

  /// Undoes a reconciliation; its exchange difference entry, if any, is reversed.
  @DELETE('/api/v1/accounting/reconciliations/{id}')
  Future<void> deleteReconciliation({
    @Path('id') required String id,
  });

  @GET('/api/v1/accounting/settings')
  Future<AccountingSettings> getSettings();

  /// Changes the ledger mode, lock date or automatic posting (audited); what is left out is kept.
  @PUT('/api/v1/accounting/settings')
  Future<AccountingSettings> putSettings({
    @Body() required AccountingSettingsInput body,
  });

  /// Gives the company the generic chart of accounts, the journals, the standard analytic.
  /// dimensions, an account for every posting role, the VAT mappings of its country and a fiscal.
  /// year for the current calendar year. Only what is missing is added.
  @POST('/api/v1/accounting/setup')
  Future<SetupResult> setup();

  @GET('/api/v1/accounting/tax-mappings')
  Future<List<TaxMapping>> listTaxMappings();

  /// Adds a tax mapping (audited).
  @POST('/api/v1/accounting/tax-mappings')
  Future<TaxMapping> createTaxMapping({
    @Body() required TaxMappingInput body,
  });

  /// Changes the account, tax code or tags of a tax mapping (audited). Its direction, regime and.
  /// rate are fixed.
  @PUT('/api/v1/accounting/tax-mappings/{id}')
  Future<TaxMapping> updateTaxMapping({
    @Path('id') required String id,
    @Body() required TaxMappingInput body,
  });

  /// Removes a tax mapping (audited). Documents with that regime and rate then fail to post.
  ///
  /// [version] - The version that was read.
  @DELETE('/api/v1/accounting/tax-mappings/{id}')
  Future<void> deleteTaxMapping({
    @Path('id') required String id,
    @Query('version') int? version,
  });

  /// Per account: the balance before the periods, the debits and credits in them, and the.
  /// balance after. Read from the account balance projection.
  ///
  /// [fiscalYearId] - Default: the fiscal year that holds today.
  ///
  /// [fromPeriod] - First period number (default 1).
  ///
  /// [toPeriod] - Last period number (default: the last of the year).
  @GET('/api/v1/accounting/trial-balance')
  Future<TrialBalance> trialBalance({
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
  });
}
