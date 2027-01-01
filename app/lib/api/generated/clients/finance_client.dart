// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/approve_invoice_input.dart';
import '../models/asset_detail.dart';
import '../models/cancel_payment_run_input.dart';
import '../models/confirm_bank_account_input.dart';
import '../models/dispute_invoice_input.dart';
import '../models/execute_payment_run_input.dart';
import '../models/finance_settings.dart';
import '../models/invoice_detail.dart';
import '../models/invoice_line_asset_input.dart';
import '../models/invoice_page.dart';
import '../models/landed_cost.dart';
import '../models/landed_cost_input.dart';
import '../models/new_credit_note_input.dart';
import '../models/new_invoice_input.dart';
import '../models/new_payment_run.dart';
import '../models/payment_run.dart';
import '../models/payment_run_created.dart';
import '../models/payment_run_summary.dart';
import '../models/receipt_line_option.dart';
import '../models/remove_run_payment_input.dart';
import '../models/run_bank_account.dart';
import '../models/supplier_bank_account.dart';
import '../models/supplier_bank_account_input.dart';
import '../models/update_finance_settings_input.dart';
import '../models/update_invoice_input.dart';

part 'finance_client.g.dart';

@RestApi()
abstract class FinanceClient {
  factory FinanceClient(Dio dio, {String? baseUrl}) = _FinanceClient;

  /// The payment runs, newest first.
  @GET('/api/v1/finance/payment-runs')
  Future<List<PaymentRunSummary>> listPaymentRuns({
    @Query('status') String? status,
  });

  /// Prepares a payment run from the approved invoices due by a date (audited).
  @POST('/api/v1/finance/payment-runs')
  Future<PaymentRunCreated> createPaymentRun({
    @Body() required NewPaymentRun body,
  });

  /// The bank accounts a payment run can pay from: in euros, with an active journal.
  @GET('/api/v1/finance/payment-runs/bank-accounts')
  Future<List<RunBankAccount>> listRunBankAccounts();

  /// A payment run with its transfers and the invoices they pay.
  @GET('/api/v1/finance/payment-runs/{id}')
  Future<PaymentRun> getPaymentRun({
    @Path('id') required String id,
  });

  /// Approves a draft run as a second person (audited).
  @POST('/api/v1/finance/payment-runs/{id}/approve')
  Future<PaymentRun> approvePaymentRun({
    @Path('id') required String id,
  });

  /// Cancels a run that was not executed (audited); its invoices are open again.
  @POST('/api/v1/finance/payment-runs/{id}/cancel')
  Future<PaymentRun> cancelPaymentRun({
    @Path('id') required String id,
    @Body() required CancelPaymentRunInput body,
  });

  /// Books an exported run on the day the bank paid it (audited).
  ///
  /// For a company that imports no statements; with statements, booking the statement line of the.
  /// batch does this.
  @POST('/api/v1/finance/payment-runs/{id}/execute')
  Future<PaymentRun> executePaymentRun({
    @Path('id') required String id,
    @Body() required ExecutePaymentRunInput body,
  });

  /// Makes the credit transfer file of an approved run (audited).
  ///
  /// The SEPA file is made once: exporting again changes nothing.
  @POST('/api/v1/finance/payment-runs/{id}/export')
  Future<PaymentRun> exportPaymentRun({
    @Path('id') required String id,
  });

  /// The run's file (`pain.001.001.03`), the same bytes at every download.
  ///
  /// Refused once it could pay something twice or to the wrong account: the run is cancelled, a.
  /// transfer was taken out after the file was made, or, before the run was executed, an invoice was.
  /// paid otherwise or a supplier's account changed.
  ///
  /// Like making it, only in a live environment, or with `ALLOW_PAYMENT_FILES_IN_NON_LIVE` set: a.
  /// copy of live data keeps the files it copied.
  @GET('/api/v1/finance/payment-runs/{id}/file')
  Future<String> paymentRunFile({
    @Path('id') required String id,
  });

  /// Takes a transfer out of a run (audited).
  ///
  /// Allowed in a draft run, or in an exported run when the bank rejected the transfer; the run's.
  /// file is not given out after that. Its invoices are open again.
  @POST('/api/v1/finance/payment-runs/{id}/payments/{payment_id}/remove')
  Future<PaymentRun> removeRunPayment({
    @Path('id') required String id,
    @Path('payment_id') required String paymentId,
    @Body() required RemoveRunPaymentInput body,
  });

  /// Undoes the execution of a run that was booked by hand, for example on a wrong day (audited).
  ///
  /// Its entry is reversed and its invoices are in payment again. A run on a bank statement is undone.
  /// there.
  @POST('/api/v1/finance/payment-runs/{id}/undo-execution')
  Future<PaymentRun> undoPaymentRunExecution({
    @Path('id') required String id,
  });

  /// Returns the match tolerances of the company.
  @GET('/api/v1/finance/settings')
  Future<FinanceSettings> getSettings();

  /// Changes the match tolerances; omitted fields keep their value.
  @PUT('/api/v1/finance/settings')
  Future<FinanceSettings> updateSettings({
    @Body() required UpdateFinanceSettingsInput body,
  });

  /// The suppliers' bank accounts, by supplier name.
  ///
  /// [unconfirmed] - Only the accounts that wait for confirmation.
  @GET('/api/v1/finance/supplier-bank-accounts')
  Future<List<SupplierBankAccount>> listSupplierBankAccounts({
    @Query('unconfirmed') bool? unconfirmed,
  });

  /// A supplier's bank account.
  ///
  /// [id] - Supplier id.
  @GET('/api/v1/finance/suppliers/{id}/bank-account')
  Future<SupplierBankAccount> getSupplierBankAccount({
    @Path('id') required String id,
  });

  /// Sets a supplier's bank account (audited).
  ///
  /// A changed account waits for a second person's confirmation before it can be paid.
  ///
  /// [id] - Supplier id.
  @PUT('/api/v1/finance/suppliers/{id}/bank-account')
  Future<SupplierBankAccount> setSupplierBankAccount({
    @Path('id') required String id,
    @Body() required SupplierBankAccountInput body,
  });

  /// Removes a supplier's bank account (audited).
  ///
  /// Transfers already prepared keep the account they were prepared with, but cannot be approved.
  /// without a confirmed account.
  ///
  /// [id] - Supplier id.
  @DELETE('/api/v1/finance/suppliers/{id}/bank-account')
  Future<void> deleteSupplierBankAccount({
    @Path('id') required String id,
  });

  /// Confirms a supplier's bank account as a second person (audited).
  ///
  /// The one who entered it cannot, unless the company lets one person pay alone.
  ///
  /// [id] - Supplier id.
  @POST('/api/v1/finance/suppliers/{id}/bank-account/confirm')
  Future<SupplierBankAccount> confirmSupplierBankAccount({
    @Path('id') required String id,
    @Body() required ConfirmBankAccountInput body,
  });

  /// The goods receipt lines costs can be spread over, of the newest receipts first.
  ///
  /// [q] - Searches the numbers of the receipt and the order, the supplier and the product.
  ///
  /// [limit] - At most this many receipts, newest first (default 50, at most 200).
  @GET('/api/v1/landed-costs/receipt-lines')
  Future<List<ReceiptLineOption>> listLandedCostReceiptLines({
    @Query('q') String? q,
    @Query('limit') int? limit,
  });

  /// Takes a landed cost back: the cost returns to the expense account (ADR 0148).
  ///
  /// [id] - Landed cost ID.
  @POST('/api/v1/landed-costs/{id}/cancel')
  Future<LandedCost> cancelLandedCost({
    @Path('id') required String id,
  });

  /// Lists supplier invoices with filters and paging.
  ///
  /// [status] - draft | matched | disputed | approved.
  ///
  /// [kind] - invoice | credit_note.
  ///
  /// [creditedInvoiceId] - Only the credit notes of this invoice.
  ///
  /// [supplierId] - Only invoices of this supplier.
  ///
  /// [purchaseOrderId] - Only invoices against this purchase order.
  ///
  /// [paymentState] - Only invoices in this payment state: not_paid, partial, paid or in_payment (ADR 0135).
  ///
  /// [q] - Searches the supplier's invoice number and the internal number.
  ///
  /// [limit] - Page size (default 50, at most 200).
  ///
  /// [offset] - Rows to skip.
  @GET('/api/v1/supplier-invoices')
  Future<InvoicePage> listInvoices({
    @Query('status') String? status,
    @Query('kind') String? kind,
    @Query('credited_invoice_id') String? creditedInvoiceId,
    @Query('supplier_id') String? supplierId,
    @Query('purchase_order_id') String? purchaseOrderId,
    @Query('payment_state') String? paymentState,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Registers a draft supplier invoice, optionally prefilled from a purchase order.
  @POST('/api/v1/supplier-invoices')
  Future<InvoiceDetail> createInvoice({
    @Body() required NewInvoiceInput body,
  });

  /// Returns a supplier invoice with its lines and the live three-way match report.
  ///
  /// [id] - Supplier invoice ID.
  @GET('/api/v1/supplier-invoices/{id}')
  Future<InvoiceDetail> getInvoice({
    @Path('id') required String id,
  });

  /// Changes a draft supplier invoice and replaces its lines.
  ///
  /// [id] - Supplier invoice ID.
  @PUT('/api/v1/supplier-invoices/{id}')
  Future<InvoiceDetail> updateInvoice({
    @Path('id') required String id,
    @Body() required UpdateInvoiceInput body,
  });

  /// Deletes a draft supplier invoice.
  ///
  /// [id] - Supplier invoice ID.
  @DELETE('/api/v1/supplier-invoices/{id}')
  Future<void> deleteInvoice({
    @Path('id') required String id,
  });

  /// Approves a matched invoice, or any draft or matched one with an override reason. An override.
  /// does not allow billing more of an order line than has been received (409).
  ///
  /// [id] - Supplier invoice ID.
  @POST('/api/v1/supplier-invoices/{id}/approve')
  Future<InvoiceDetail> approveInvoice({
    @Path('id') required String id,
    @Body() required ApproveInvoiceInput body,
  });

  /// Registers a draft credit note for an approved supplier invoice (ADR 0135).
  ///
  /// [id] - Supplier invoice ID.
  @POST('/api/v1/supplier-invoices/{id}/credit-notes')
  Future<InvoiceDetail> createCreditNote({
    @Path('id') required String id,
    @Body() required NewCreditNoteInput body,
  });

  /// Disputes an invoice with a reason.
  ///
  /// [id] - Supplier invoice ID.
  @POST('/api/v1/supplier-invoices/{id}/dispute')
  Future<InvoiceDetail> disputeInvoice({
    @Path('id') required String id,
    @Body() required DisputeInvoiceInput body,
  });

  /// The landed costs of a supplier invoice, newest first, with those taken back.
  ///
  /// [id] - Supplier invoice ID.
  @GET('/api/v1/supplier-invoices/{id}/landed-costs')
  Future<List<LandedCost>> listLandedCosts({
    @Path('id') required String id,
  });

  /// Makes a draft asset of a free line of an approved supplier invoice, or one per unit.
  @POST('/api/v1/supplier-invoices/{id}/lines/{line_id}/assets')
  Future<List<AssetDetail>> createInvoiceLineAssets({
    @Path('id') required String id,
    @Path('line_id') required String lineId,
    @Body() required InvoiceLineAssetInput body,
  });

  /// Spreads a free line of an approved supplier invoice over goods receipt lines (ADR 0148).
  @POST('/api/v1/supplier-invoices/{id}/lines/{line_id}/landed-cost')
  Future<LandedCost> createLandedCost({
    @Path('id') required String id,
    @Path('line_id') required String lineId,
    @Body() required LandedCostInput body,
  });

  /// What spreading the line would do, without doing it: the share of each receipt line, and how.
  /// much of it is for goods still in stock.
  @POST('/api/v1/supplier-invoices/{id}/lines/{line_id}/landed-cost/preview')
  Future<LandedCost> previewLandedCost({
    @Path('id') required String id,
    @Path('line_id') required String lineId,
    @Body() required LandedCostInput body,
  });

  /// Takes a disputed or matched invoice back to draft.
  ///
  /// [id] - Supplier invoice ID.
  @POST('/api/v1/supplier-invoices/{id}/reopen')
  Future<InvoiceDetail> reopenInvoice({
    @Path('id') required String id,
  });

  /// Re-evaluates the match: all lines ok makes the invoice matched, otherwise it stays draft.
  ///
  /// [id] - Supplier invoice ID.
  @POST('/api/v1/supplier-invoices/{id}/submit-match')
  Future<InvoiceDetail> submitMatch({
    @Path('id') required String id,
  });
}
