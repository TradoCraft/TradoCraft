// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'invoice_line.dart';
import 'match_report.dart';

part 'invoice_detail.g.dart';

/// An invoice with its lines and the live match report.
@JsonSerializable()
class InvoiceDetail {
  const InvoiceDetail({
    required this.companyId,
    required this.createdAt,
    required this.createdByUserId,
    required this.currency,
    required this.disputeReason,
    required this.dueDate,
    required this.grossTotal,
    required this.id,
    required this.invoiceDate,
    required this.invoiceNumber,
    required this.kind,
    required this.netTotal,
    required this.notes,
    required this.number,
    required this.overrideReason,
    required this.remittanceReference,
    required this.status,
    required this.supplierId,
    required this.supplierName,
    required this.updatedAt,
    required this.vatRegime,
    required this.vatTotal,
    required this.lines,
    required this.matchReport,
    required this.reverseChargeVat,
    this.amountDue,
    this.approvedAt,
    this.approvedByUserId,
    this.creditedInvoiceId,
    this.creditedInvoiceNumber,
    this.paymentState,
    this.purchaseOrderId,
    this.purchaseOrderNumber,
  });
  
  factory InvoiceDetail.fromJson(Map<String, Object?> json) => _$InvoiceDetailFromJson(json);
  
  /// What is still to be paid, in the invoice currency, from the payments matched with its.
  /// approval in the ledger. Null while the approval is not in the ledger.
  @JsonKey(includeIfNull: false,name: 'amount_due')
  final String? amountDue;

  /// When it was approved.
  @JsonKey(includeIfNull: false,name: 'approved_at')
  final DateTime? approvedAt;

  /// Who approved it.
  @JsonKey(includeIfNull: false,name: 'approved_by_user_id')
  final String? approvedByUserId;

  /// Owning company.
  @JsonKey(name: 'company_id')
  final String companyId;

  /// Creation time.
  @JsonKey(name: 'created_at')
  final DateTime createdAt;

  /// Who registered the invoice.
  @JsonKey(name: 'created_by_user_id')
  final String createdByUserId;

  /// The invoice a credit note credits.
  @JsonKey(includeIfNull: false,name: 'credited_invoice_id')
  final String? creditedInvoiceId;

  /// Internal number of that invoice.
  @JsonKey(includeIfNull: false,name: 'credited_invoice_number')
  final String? creditedInvoiceNumber;

  /// Currency; equals the purchase order's currency when there is one.
  final String currency;

  /// Why the invoice was disputed (while disputed).
  @JsonKey(name: 'dispute_reason')
  final String disputeReason;

  /// Payment due date (default: invoice date plus the supplier's payment terms).
  @JsonKey(name: 'due_date')
  final DateTime dueDate;

  /// Net plus VAT.
  @JsonKey(name: 'gross_total')
  final String grossTotal;

  /// Invoice id.
  final String id;

  /// Date on the invoice.
  @JsonKey(name: 'invoice_date')
  final DateTime invoiceDate;

  /// The supplier's own invoice number; unique per supplier.
  @JsonKey(name: 'invoice_number')
  final String invoiceNumber;

  /// invoice | credit_note
  final String kind;

  /// Sum of the line net amounts.
  @JsonKey(name: 'net_total')
  final String netTotal;

  /// Free notes.
  final String notes;

  /// Internal document number, e.g. `SI2027-00001`.
  final String number;

  /// Reason given when the invoice was approved against a failed match.
  @JsonKey(name: 'override_reason')
  final String overrideReason;

  /// not_paid | partial | paid, from the same matching, or in_payment while an open invoice.
  /// is in a payment run; null while not in the ledger.
  @JsonKey(includeIfNull: false,name: 'payment_state')
  final String? paymentState;

  /// The purchase order the invoice is matched against, if any.
  @JsonKey(includeIfNull: false,name: 'purchase_order_id')
  final String? purchaseOrderId;

  /// Number of that purchase order, read through purchasing.
  @JsonKey(includeIfNull: false,name: 'purchase_order_number')
  final String? purchaseOrderNumber;

  /// The reference the supplier asks to be paid with; empty pays with the invoice number.
  @JsonKey(name: 'remittance_reference')
  final String remittanceReference;

  /// draft | matched | disputed | approved
  final String status;

  /// Supplier (purchasing).
  @JsonKey(name: 'supplier_id')
  final String supplierId;

  /// Supplier name, read through purchasing.
  @JsonKey(name: 'supplier_name')
  final String supplierName;

  /// Last change.
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;

  /// domestic (the supplier charged VAT or none is due) | domestic_reverse_charge | intra_eu |.
  /// outside_eu.
  @JsonKey(name: 'vat_regime')
  final String vatRegime;

  /// Sum of the line VAT amounts.
  @JsonKey(name: 'vat_total')
  final String vatTotal;

  /// The lines in order.
  final List<InvoiceLine> lines;

  /// The three-way match evaluated now.
  @JsonKey(name: 'match_report')
  final MatchReport matchReport;

  /// The VAT the company owes itself on the lines (reverse charge), in the invoice currency. It.
  /// is not part of the totals.
  @JsonKey(name: 'reverse_charge_vat')
  final String reverseChargeVat;

  Map<String, Object?> toJson() => _$InvoiceDetailToJson(this);
}
