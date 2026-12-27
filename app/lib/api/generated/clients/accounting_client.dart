// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'dart:convert';
import 'dart:io';

import 'dart:typed_data';
import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/account.dart';
import '../models/account_input.dart';
import '../models/account_ledger.dart';
import '../models/account_mapping.dart';
import '../models/account_mapping_input.dart';
import '../models/accounting_settings.dart';
import '../models/accounting_settings_input.dart';
import '../models/activate_asset_input.dart';
import '../models/aged_balances.dart';
import '../models/aged_item.dart';
import '../models/analytic_account.dart';
import '../models/analytic_account_input.dart';
import '../models/analytic_balance.dart';
import '../models/analytic_dimension.dart';
import '../models/analytic_dimension_input.dart';
import '../models/analytic_requirement.dart';
import '../models/analytic_requirement_input.dart';
import '../models/asset_category.dart';
import '../models/asset_category_input.dart';
import '../models/asset_detail.dart';
import '../models/asset_input.dart';
import '../models/asset_list.dart';
import '../models/backfill_input.dart';
import '../models/backfill_report.dart';
import '../models/bank_account.dart';
import '../models/bank_account_input.dart';
import '../models/bank_statement.dart';
import '../models/bank_statement_detail.dart';
import '../models/belgian_vat_lines.dart';
import '../models/belgian_vat_return.dart';
import '../models/book_bank_line.dart';
import '../models/budget.dart';
import '../models/budget_detail.dart';
import '../models/budget_input.dart';
import '../models/budget_line.dart';
import '../models/budget_line_input.dart';
import '../models/budget_report.dart';
import '../models/budget_status_input.dart';
import '../models/client_listing.dart';
import '../models/confirm_bank_statement.dart';
import '../models/customer_statement.dart';
import '../models/depreciation_input.dart';
import '../models/depreciation_preview.dart';
import '../models/depreciation_run.dart';
import '../models/disposal_preview.dart';
import '../models/dispose_asset_input.dart';
import '../models/entry_list.dart';
import '../models/export_input.dart';
import '../models/financial_report_format.dart';
import '../models/financial_report_name.dart';
import '../models/financial_statement.dart';
import '../models/fiscal_period.dart';
import '../models/fiscal_year.dart';
import '../models/fiscal_year_input.dart';
import '../models/intra_eu_listing.dart';
import '../models/journal.dart';
import '../models/journal_entry.dart';
import '../models/journal_entry_input.dart';
import '../models/journal_input.dart';
import '../models/ledger_export.dart';
import '../models/ledger_integrity.dart';
import '../models/ledger_rebuilt.dart';
import '../models/link_bank_line.dart';
import '../models/new_budget_input.dart';
import '../models/open_item.dart';
import '../models/payment.dart';
import '../models/payment_input.dart';
import '../models/pending_export.dart';
import '../models/post_input.dart';
import '../models/posting_role.dart';
import '../models/reconcile_input.dart';
import '../models/reconciliation.dart';
import '../models/report_layout.dart';
import '../models/report_layout_input.dart';
import '../models/revaluation.dart';
import '../models/revaluation_input.dart';
import '../models/revaluation_preview.dart';
import '../models/reverse_entry_input.dart';
import '../models/same_bank_line.dart';
import '../models/send_statement_input.dart';
import '../models/sent_statement.dart';
import '../models/setup_result.dart';
import '../models/tax_mapping.dart';
import '../models/tax_mapping_input.dart';
import '../models/trial_balance.dart';
import '../models/undo_asset_input.dart';
import '../models/undo_bank_line.dart';
import '../models/vat_report.dart';
import '../models/vat_report_lines.dart';
import '../models/year_close_input.dart';
import '../models/year_close_preview.dart';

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
  ///
  /// [analyticAccountId] - Only the lines on this analytic account.
  ///
  /// [withoutDimensionId] - Only the lines without a value of this dimension.
  ///
  /// [withoutClosing] - Leaves out the entries of closing journals, as the budget report does.
  @GET('/api/v1/accounting/accounts/{id}/ledger')
  Future<AccountLedger> accountLedger({
    @Path('id') required String id,
    @Query('from') DateTime? from,
    @Query('to') DateTime? to,
    @Query('partner_id') String? partnerId,
    @Query('analytic_account_id') String? analyticAccountId,
    @Query('without_dimension_id') String? withoutDimensionId,
    @Query('without_closing') bool? withoutClosing,
  });

  /// What customers owe, or what is owed to suppliers, at the end of a day, per partner and by how.
  /// long it is overdue.
  ///
  /// [partnerType] - customer (what customers owe) | supplier (what is owed to suppliers).
  ///
  /// [day] - The day at whose end is counted; today when left out.
  ///
  /// [days] - Where the columns end, in days overdue: 1 to 6 rising numbers (default `30,60,90`). The.
  /// last column holds what is overdue for longer.
  @GET('/api/v1/accounting/aged-balances')
  Future<AgedBalances> agedBalances({
    @Query('partner_type') required String partnerType,
    @Query('day') DateTime? day,
    @Query('days') String? days,
  });

  /// The items behind one row of the aged balances, the oldest due first.
  ///
  /// [partnerType] - customer | supplier.
  ///
  /// [day] - The day at whose end is counted; today when left out.
  ///
  /// [partnerId] - The items of this partner; those without a partner when left out.
  @GET('/api/v1/accounting/aged-balances/items')
  Future<List<AgedItem>> agedItems({
    @Query('partner_type') required String partnerType,
    @Query('day') DateTime? day,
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

  /// The asset categories, by name.
  @GET('/api/v1/accounting/asset-categories')
  Future<List<AssetCategory>> listAssetCategories();

  /// Adds an asset category (audited).
  @POST('/api/v1/accounting/asset-categories')
  Future<AssetCategory> createAssetCategory({
    @Body() required AssetCategoryInput body,
  });

  /// Changes an asset category (audited). Assets that are active keep their accounts and terms.
  @PUT('/api/v1/accounting/asset-categories/{id}')
  Future<AssetCategory> updateAssetCategory({
    @Path('id') required String id,
    @Body() required AssetCategoryInput body,
  });

  /// Deletes an asset category that no asset has (audited).
  @DELETE('/api/v1/accounting/asset-categories/{id}')
  Future<void> deleteAssetCategory({
    @Path('id') required String id,
  });

  /// The assets, newest first.
  ///
  /// [status] - One or more of draft, active and disposed, comma separated.
  ///
  /// [categoryId] - One or more category ids, comma separated.
  ///
  /// [q] - Number or name contains this.
  @GET('/api/v1/accounting/assets')
  Future<AssetList> listAssets({
    @Query('status') String? status,
    @Query('category_id') String? categoryId,
    @Query('source_type') String? sourceType,
    @Query('source_id') String? sourceId,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Adds a draft asset.
  @POST('/api/v1/accounting/assets')
  Future<AssetDetail> createAsset({
    @Body() required AssetInput body,
  });

  /// An asset with its depreciation, posted and still to come.
  @GET('/api/v1/accounting/assets/{id}')
  Future<AssetDetail> getAsset({
    @Path('id') required String id,
  });

  /// Changes an asset (audited). Once it is active, what it cost and when it started are fixed; a.
  /// change of its life, method, rate or salvage value counts for the months not posted yet.
  @PUT('/api/v1/accounting/assets/{id}')
  Future<AssetDetail> updateAsset({
    @Path('id') required String id,
    @Body() required AssetInput body,
  });

  /// Deletes a draft asset (audited). Entries that were undone stay in the ledger.
  @DELETE('/api/v1/accounting/assets/{id}')
  Future<void> deleteAsset({
    @Path('id') required String id,
  });

  /// Activates a draft: its depreciation can be posted from now on. When it comes from another.
  /// account, an entry moves its value to the asset account.
  @POST('/api/v1/accounting/assets/{id}/activate')
  Future<AssetDetail> activateAsset({
    @Path('id') required String id,
    @Body() required ActivateAssetInput body,
  });

  /// What selling or disposing of an asset would book. Books nothing.
  @GET('/api/v1/accounting/assets/{id}/disposal')
  Future<DisposalPreview> previewAssetDisposal({
    @Path('id') required String id,
    @Query('disposed_on') required DateTime disposedOn,
    @Query('proceeds') String? proceeds,
  });

  /// Sells or disposes of an active asset (audited): posts its depreciation up to the day, then takes.
  /// it out of the books with the profit or loss.
  @POST('/api/v1/accounting/assets/{id}/disposal')
  Future<AssetDetail> disposeAsset({
    @Path('id') required String id,
    @Body() required DisposeAssetInput body,
  });

  /// Takes an active asset without depreciation back to draft, and reverses the entry that moved.
  /// its value.
  @POST('/api/v1/accounting/assets/{id}/draft')
  Future<AssetDetail> assetToDraft({
    @Path('id') required String id,
    @Body() required UndoAssetInput body,
  });

  /// Undoes the last month of depreciation of an asset with a reversal.
  @POST('/api/v1/accounting/assets/{id}/undo-depreciation')
  Future<AssetDetail> undoAssetDepreciation({
    @Path('id') required String id,
    @Body() required UndoAssetInput body,
  });

  /// Takes the disposal of an asset back (audited), with the depreciation it posted. The asset is.
  /// active again.
  @POST('/api/v1/accounting/assets/{id}/undo-disposal')
  Future<AssetDetail> undoAssetDisposal({
    @Path('id') required String id,
    @Body() required UndoAssetInput body,
  });

  /// Posts the documents booked while automatic posting was off (ADR 0129).
  ///
  /// Needs `accounting.admin` and automatic posting on.
  /// All or nothing: a document that cannot be posted fails the whole run with an error naming it.
  /// The exception is a landed cost whose invoice or credit note is not in the ledger on the expense.
  /// account: the run leaves it out, posts the rest and names it in `blocked`, to be booked by hand.
  @POST('/api/v1/accounting/backfill')
  Future<BackfillReport> backfill({
    @Body() required BackfillInput body,
  });

  /// The bank accounts of the company with their last balance.
  @GET('/api/v1/accounting/bank-accounts')
  Future<List<BankAccount>> listBankAccounts();

  /// Adds a bank account (audited).
  @POST('/api/v1/accounting/bank-accounts')
  Future<BankAccount> createBankAccount({
    @Body() required BankAccountInput body,
  });

  /// Changes a bank account (audited).
  @PUT('/api/v1/accounting/bank-accounts/{id}')
  Future<BankAccount> updateBankAccount({
    @Path('id') required String id,
    @Body() required BankAccountInput body,
  });

  /// Books a movement and matches it with the open items it settles.
  @POST('/api/v1/accounting/bank-lines/{id}/book')
  Future<BankStatementDetail> bookBankLine({
    @Path('id') required String id,
    @Body() required BookBankLine body,
  });

  /// Says that a movement that may be on another statement too is the same one (audited). Nothing is.
  /// left to do for it.
  @POST('/api/v1/accounting/bank-lines/{id}/duplicate')
  Future<BankStatementDetail> markBankLineDuplicate({
    @Path('id') required String id,
    @Body() required SameBankLine body,
  });

  /// Links a movement to a payment that is in the ledger already; nothing is booked.
  @POST('/api/v1/accounting/bank-lines/{id}/link')
  Future<BankStatementDetail> linkBankLine({
    @Path('id') required String id,
    @Body() required LinkBankLine body,
  });

  /// Opens a movement again: its entry is reversed after its matches are undone, and a linked payment.
  /// is only let go.
  @POST('/api/v1/accounting/bank-lines/{id}/undo')
  Future<BankStatementDetail> undoBankLine({
    @Path('id') required String id,
    @Body() required UndoBankLine body,
  });

  /// The last 500 statements, the newest first.
  @GET('/api/v1/accounting/bank-statements')
  Future<List<BankStatement>> listBankStatements({
    @Query('bank_account_id') String? bankAccountId,
  });

  /// Imports a file with one or more statements, all or none. The request body is the file itself: CODA.
  /// (version 2) or CAMT.053, at most 10 MB. A damaged file, a statement that does not add up, an.
  /// unknown account and a statement that was imported before are refused. Movements that are on.
  /// another statement of the account too are kept as duplicates, with nothing left to do; where it is.
  /// not sure, a person says so.
  ///
  /// [body] - The raw bytes of a file.
  @POST('/api/v1/accounting/bank-statements')
  Future<List<BankStatement>> importBankStatements({
    @Body() required File body,
    @Query('filename') String? filename,
  });

  /// A statement with its movements and, for the open ones, what they probably are.
  @GET('/api/v1/accounting/bank-statements/{id}')
  Future<BankStatementDetail> getBankStatement({
    @Path('id') required String id,
  });

  /// Deletes a statement none of whose movements is booked or linked (audited), to import it again.
  @DELETE('/api/v1/accounting/bank-statements/{id}')
  Future<void> deleteBankStatement({
    @Path('id') required String id,
  });

  /// Books the certain proposals that a person looked at, all or none; other movements stay as they.
  /// are. When one of them is not certain any more, or for other items, nothing is booked.
  @POST('/api/v1/accounting/bank-statements/{id}/confirm')
  Future<BankStatementDetail> confirmBankStatement({
    @Path('id') required String id,
    @Body() required ConfirmBankStatement body,
  });

  /// The customers with a Belgian VAT number and more than 250 euro of turnover in a calendar year.
  ///
  /// [year] - The calendar year; default: the last one that is over.
  ///
  /// [language] - The language of the messages; default: that of the company.
  @GET('/api/v1/accounting/belgian-client-listing')
  Future<ClientListing> belgianClientListing({
    @Query('year') int? year,
    @Query('language') String? language,
  });

  /// The Belgian client listing as PDF, CSV or Excel file.
  @GET('/api/v1/accounting/belgian-client-listing/file')
  @DioResponseType(ResponseType.stream)
  Stream<String> belgianClientListingFile({
    @Query('format') required FinancialReportFormat format,
    @Query('year') int? year,
    @Query('language') String? language,
  });

  /// The Belgian client listing as the XML file that Intervat takes.
  ///
  /// [year] - The calendar year; default: the last one that is over.
  ///
  /// [replaces] - The reference Intervat gave the listing that this one replaces.
  ///
  /// [language] - The language of what is wrong; default: that of the company.
  @GET('/api/v1/accounting/belgian-client-listing/intervat')
  @DioResponseType(ResponseType.stream)
  Stream<String> belgianClientListingIntervat({
    @Query('year') int? year,
    @Query('replaces') String? replaces,
    @Query('language') String? language,
  });

  /// Goods and services to customers with a VAT number of another EU country, over fiscal periods.
  ///
  /// [fiscalYearId] - Default: the fiscal year that holds today.
  ///
  /// [fromPeriod] - First period number (default 1).
  ///
  /// [toPeriod] - Last period number (default: the last of the year).
  ///
  /// [language] - The language of the messages; default: that of the company.
  @GET('/api/v1/accounting/belgian-intra-eu-listing')
  Future<IntraEuListing> belgianIntraEuListing({
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('language') String? language,
  });

  /// The Belgian intra-EU listing as PDF, CSV or Excel file.
  @GET('/api/v1/accounting/belgian-intra-eu-listing/file')
  @DioResponseType(ResponseType.stream)
  Stream<String> belgianIntraEuListingFile({
    @Query('format') required FinancialReportFormat format,
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('language') String? language,
  });

  /// The Belgian intra-EU listing as the XML file that Intervat takes.
  ///
  /// [replaces] - The reference Intervat gave the listing that this one replaces.
  ///
  /// [language] - The language of what is wrong; default: that of the company.
  @GET('/api/v1/accounting/belgian-intra-eu-listing/intervat')
  @DioResponseType(ResponseType.stream)
  Stream<String> belgianIntraEuListingIntervat({
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('replaces') String? replaces,
    @Query('language') String? language,
  });

  /// Budget against actual per account over whole fiscal periods.
  ///
  /// [budgetId] - Default: the budget of the fiscal year that was approved last.
  ///
  /// [fiscalYearId] - Default: that of the budget, else the fiscal year that holds today.
  ///
  /// [fromPeriod] - First period number (default 1).
  ///
  /// [toPeriod] - Last period number (default: the last of the year).
  ///
  /// [dimensionId] - A group per value of this dimension, and one for what has no value.
  ///
  /// [analyticAccountId] - Only what is planned and booked on this analytic account.
  ///
  /// [language] - The language of the account names; default: that of the company.
  @GET('/api/v1/accounting/budget-report')
  Future<BudgetReport> budgetReport({
    @Query('budget_id') String? budgetId,
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('dimension_id') String? dimensionId,
    @Query('analytic_account_id') String? analyticAccountId,
    @Query('language') String? language,
  });

  /// The budgets, of the latest fiscal year first.
  @GET('/api/v1/accounting/budgets')
  Future<List<Budget>> listBudgets({
    @Query('fiscal_year_id') String? fiscalYearId,
  });

  /// Adds a budget as a draft, empty or with the lines of another one (audited).
  @POST('/api/v1/accounting/budgets')
  Future<BudgetDetail> createBudget({
    @Body() required NewBudgetInput body,
  });

  /// A budget with its lines.
  @GET('/api/v1/accounting/budgets/{id}')
  Future<BudgetDetail> getBudget({
    @Path('id') required String id,
  });

  /// Changes the name and notes of a draft budget (audited).
  @PUT('/api/v1/accounting/budgets/{id}')
  Future<Budget> updateBudget({
    @Path('id') required String id,
    @Body() required BudgetInput body,
  });

  /// Deletes a draft budget with its lines (audited).
  @DELETE('/api/v1/accounting/budgets/{id}')
  Future<void> deleteBudget({
    @Path('id') required String id,
  });

  /// Approves a budget: it no longer changes, and the reports of its year use the one approved.
  /// last (audited).
  @POST('/api/v1/accounting/budgets/{id}/approve')
  Future<Budget> approveBudget({
    @Path('id') required String id,
    @Body() required BudgetStatusInput body,
  });

  /// Takes an approved budget back to draft (audited).
  @POST('/api/v1/accounting/budgets/{id}/draft')
  Future<Budget> budgetToDraft({
    @Path('id') required String id,
    @Body() required BudgetStatusInput body,
  });

  /// Adds a line to a draft budget (audited).
  @POST('/api/v1/accounting/budgets/{id}/lines')
  Future<BudgetLine> createBudgetLine({
    @Path('id') required String id,
    @Body() required BudgetLineInput body,
  });

  /// Changes a line of a draft budget (audited).
  @PUT('/api/v1/accounting/budgets/{id}/lines/{line_id}')
  Future<BudgetLine> updateBudgetLine({
    @Path('id') required String id,
    @Path('line_id') required String lineId,
    @Body() required BudgetLineInput body,
  });

  /// Deletes a line of a draft budget (audited).
  @DELETE('/api/v1/accounting/budgets/{id}/lines/{line_id}')
  Future<void> deleteBudgetLine({
    @Path('id') required String id,
    @Path('line_id') required String lineId,
  });

  /// What a customer owes on a day, per currency.
  ///
  /// [day] - The day at whose end is counted; today when left out.
  @GET('/api/v1/accounting/customer-statements/{customer_id}')
  Future<CustomerStatement> getStatement({
    @Path('customer_id') required String customerId,
    @Query('day') DateTime? day,
  });

  /// The statement as PDF, in the customer's language.
  ///
  /// [day] - The day at whose end is counted; today when left out.
  @GET('/api/v1/accounting/customer-statements/{customer_id}/pdf')
  @DioResponseType(ResponseType.stream)
  Stream<String> statementPdf({
    @Path('customer_id') required String customerId,
    @Query('day') DateTime? day,
  });

  /// Mails the statement to the customer, as a PDF in the customer's language (audited).
  @POST('/api/v1/accounting/customer-statements/{customer_id}/send')
  Future<SentStatement> sendStatement({
    @Path('customer_id') required String customerId,
    @Body() required SendStatementInput body,
  });

  /// The depreciation that is due up to a day. Books nothing.
  ///
  /// [through] - Months that end on or before this day, at most the end of the current month.
  @GET('/api/v1/accounting/depreciation')
  Future<DepreciationPreview> previewDepreciation({
    @Query('through') required DateTime through,
  });

  /// Posts the depreciation that is due up to a day: one entry per asset and month.
  @POST('/api/v1/accounting/depreciation')
  Future<DepreciationRun> postDepreciation({
    @Body() required DepreciationInput body,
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

  /// Closes a fiscal year (audited): books its result to equity and closes its periods.
  ///
  /// Needs `accounting.admin` and `accounting.post`. The closing entry is posted whether the last.
  /// period is still open or not, and whatever the lock date.
  @POST('/api/v1/accounting/fiscal-years/{id}/close')
  Future<FiscalYear> closeYear({
    @Path('id') required String id,
    @Body() required YearCloseInput body,
  });

  /// What closing a fiscal year would book, and what stands in its way.
  @GET('/api/v1/accounting/fiscal-years/{id}/close-preview')
  Future<YearClosePreview> previewYearClose({
    @Path('id') required String id,
  });

  /// Locks a closed fiscal year for good (audited): it can never be reopened.
  @POST('/api/v1/accounting/fiscal-years/{id}/lock')
  Future<FiscalYear> lockYear({
    @Path('id') required String id,
  });

  /// Reopens a closed fiscal year (audited): reverses its closing entry. Its periods stay closed.
  ///
  /// Needs `accounting.admin` and `accounting.post`. Refused when a later year is closed, or when.
  /// the last period of the year is locked.
  @POST('/api/v1/accounting/fiscal-years/{id}/reopen')
  Future<FiscalYear> reopenYear({
    @Path('id') required String id,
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

  /// Reopens a closed period (audited). A locked period stays locked, and so do the periods of a.
  /// closed year until the year is reopened.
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

  /// The generic layouts, then the company's own.
  @GET('/api/v1/accounting/report-layouts')
  Future<List<ReportLayout>> listReportLayouts();

  /// Adds a layout (audited).
  @POST('/api/v1/accounting/report-layouts')
  Future<ReportLayout> createReportLayout({
    @Body() required ReportLayoutInput body,
  });

  /// Changes a layout (audited).
  @PUT('/api/v1/accounting/report-layouts/{id}')
  Future<ReportLayout> updateReportLayout({
    @Path('id') required String id,
    @Body() required ReportLayoutInput body,
  });

  /// Deletes a layout (audited). Reports then use the generic one again if it was the default.
  @DELETE('/api/v1/accounting/report-layouts/{id}')
  Future<void> deleteReportLayout({
    @Path('id') required String id,
  });

  /// The figures of the Belgian VAT return over fiscal periods.
  ///
  /// [fiscalYearId] - Default: the fiscal year that holds today.
  ///
  /// [fromPeriod] - First period number (default 1).
  ///
  /// [toPeriod] - Last period number (default: the last of the year).
  ///
  /// [language] - The language of the names; default: that of the company.
  @GET('/api/v1/accounting/reports/belgian-vat-return')
  Future<BelgianVatReturn> belgianVatReturn({
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('language') String? language,
  });

  /// The Belgian VAT return as the XML file that Intervat takes.
  ///
  /// [fiscalYearId] - Default: the fiscal year that holds today.
  ///
  /// [fromPeriod] - First period number (default 1).
  ///
  /// [toPeriod] - Last period number (default: the last of the year).
  ///
  /// [refund] - Asks to pay out the VAT that comes back.
  ///
  /// [noClientListing] - Says that there is nobody to put on the yearly client listing.
  ///
  /// [replaces] - The reference Intervat gave the return that this one replaces.
  ///
  /// [language] - The language of what is wrong; default: that of the company.
  @GET('/api/v1/accounting/reports/belgian-vat-return/intervat')
  @DioResponseType(ResponseType.stream)
  Stream<String> belgianVatReturnIntervat({
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('refund') bool? refund,
    @Query('no_client_listing') bool? noClientListing,
    @Query('replaces') String? replaces,
    @Query('language') String? language,
  });

  /// The entries behind one grid of the Belgian VAT return, by date.
  ///
  /// [grid] - The grid, such as 03.
  @GET('/api/v1/accounting/reports/belgian-vat-return/lines')
  Future<BelgianVatLines> belgianVatReturnLines({
    @Query('grid') required String grid,
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
  });

  /// The profit and loss account or the cash flow statement over fiscal periods, or the balance.
  /// sheet at the end of one.
  ///
  /// [kind] - profit_loss | balance_sheet | cash_flow.
  ///
  /// [layoutId] - Default: the company's default layout, else the generic one.
  ///
  /// [fiscalYearId] - Default: the fiscal year that holds today.
  ///
  /// [fromPeriod] - First period number (default 1). A balance sheet is of the end of the last period.
  ///
  /// [toPeriod] - Last period number (default: the last of the year).
  ///
  /// [compare] - Columns next to it: previous_year (the same periods), previous_period (as many periods.
  /// just before) or periods (one column per period).
  ///
  /// [dimensionId] - Profit and loss: one column per value of this dimension.
  ///
  /// [analyticAccountId] - Profit and loss: only what is booked on this analytic account.
  ///
  /// [language] - The language of the labels and account names; default: that of the company.
  @GET('/api/v1/accounting/reports/statement')
  Future<FinancialStatement> financialStatement({
    @Query('kind') required String kind,
    @Query('layout_id') String? layoutId,
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('compare') String? compare,
    @Query('dimension_id') String? dimensionId,
    @Query('analytic_account_id') String? analyticAccountId,
    @Query('language') String? language,
  });

  /// What was booked per VAT grid over fiscal periods.
  ///
  /// [fiscalYearId] - Default: the fiscal year that holds today.
  ///
  /// [fromPeriod] - First period number (default 1).
  ///
  /// [toPeriod] - Last period number (default: the last of the year).
  @GET('/api/v1/accounting/reports/vat')
  Future<VatReport> vatReport({
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
  });

  /// The lines behind one grid, or those of one account without a grid, by date.
  ///
  /// [tag] - The lines with this grid tag.
  ///
  /// [accountId] - Or: the lines on this account without a tag.
  @GET('/api/v1/accounting/reports/vat/lines')
  Future<VatReportLines> vatReportLines({
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('tag') String? tag,
    @Query('account_id') String? accountId,
  });

  /// A financial report as PDF, CSV or Excel file.
  ///
  /// [fiscalYearId] - Default: the fiscal year that holds today.
  ///
  /// [language] - The language of the headings; default: that of the company.
  ///
  /// [layoutId] - Profit and loss, balance sheet, cash flow: as for the report on the screen.
  ///
  /// [linesOnly] - Profit and loss, balance sheet, cash flow: leave out the accounts under the lines.
  ///
  /// [fromAccount] - General ledger: the first account code.
  ///
  /// [toAccount] - General ledger: the last account code, with everything that starts with it.
  ///
  /// [journalId] - Journals: only this one.
  ///
  /// [budgetId] - Budget: this one; default: the one of the year that was approved last.
  @GET('/api/v1/accounting/reports/{report}/export')
  @DioResponseType(ResponseType.stream)
  Stream<String> exportFinancialReport({
    @Path('report') required FinancialReportName report,
    @Query('format') required FinancialReportFormat format,
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('from_period') int? fromPeriod,
    @Query('to_period') int? toPeriod,
    @Query('language') String? language,
    @Query('layout_id') String? layoutId,
    @Query('compare') String? compare,
    @Query('dimension_id') String? dimensionId,
    @Query('analytic_account_id') String? analyticAccountId,
    @Query('lines_only') bool? linesOnly,
    @Query('from_account') String? fromAccount,
    @Query('to_account') String? toAccount,
    @Query('journal_id') String? journalId,
    @Query('budget_id') String? budgetId,
  });

  /// The revaluations, the latest day first.
  @GET('/api/v1/accounting/revaluations')
  Future<List<Revaluation>> listRevaluations();

  /// Books the unrealised exchange differences of the open items on a day, and takes them back the.
  /// day after.
  @POST('/api/v1/accounting/revaluations')
  Future<Revaluation> createRevaluation({
    @Body() required RevaluationInput body,
  });

  /// What the open items in a foreign currency are worth at the rates of a day. Books nothing.
  ///
  /// [day] - The day whose rates count, at most today.
  @GET('/api/v1/accounting/revaluations/preview')
  Future<RevaluationPreview> previewRevaluation({
    @Query('day') required DateTime day,
  });

  /// Undoes a revaluation with the opposite entries.
  @DELETE('/api/v1/accounting/revaluations/{id}')
  Future<void> undoRevaluation({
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
