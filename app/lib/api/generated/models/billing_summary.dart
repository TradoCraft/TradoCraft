// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'billing_summary.g.dart';

@JsonSerializable()
class BillingSummary {
  const BillingSummary({
    required this.currency,
    required this.customerId,
    required this.customerName,
    required this.documentDate,
    required this.einvoiceAttention,
    required this.grossTotal,
    required this.id,
    required this.isLegacy,
    required this.kind,
    required this.netTotal,
    required this.reason,
    required this.status,
    required this.vatTotal,
    this.amountDue,
    this.deliveryNoteId,
    this.dueDate,
    this.einvoiceStatus,
    this.evidenceReference,
    this.number,
    this.paymentState,
    this.postedAt,
    this.sourceInvoiceId,
    this.sourceInvoiceNumber,
  });
  
  factory BillingSummary.fromJson(Map<String, Object?> json) => _$BillingSummaryFromJson(json);
  
  /// What is still to be paid (or refunded, for a credit note), in the document currency, from.
  /// what is matched with its entry in the ledger (ADR 0135). Null while it is not in the ledger.
  @JsonKey(includeIfNull: false,name: 'amount_due')
  final String? amountDue;
  final String currency;
  @JsonKey(name: 'customer_id')
  final String customerId;
  @JsonKey(name: 'customer_name')
  final String customerName;
  @JsonKey(includeIfNull: false,name: 'delivery_note_id')
  final String? deliveryNoteId;
  @JsonKey(name: 'document_date')
  final DateTime documentDate;
  @JsonKey(includeIfNull: false,name: 'due_date')
  final DateTime? dueDate;

  /// Somebody has to look at the electronic invoice. Only in the list.
  @JsonKey(name: 'einvoice_attention')
  final bool einvoiceAttention;

  /// Where its electronic invoice stands: the status of the transmission, `not_sent` when one is.
  /// needed, or `other_delivery`. Null when there is nothing to say. Only in the list.
  @JsonKey(includeIfNull: false,name: 'einvoice_status')
  final String? einvoiceStatus;
  @JsonKey(includeIfNull: false,name: 'evidence_reference')
  final String? evidenceReference;
  @JsonKey(name: 'gross_total')
  final String grossTotal;
  final String id;
  @JsonKey(name: 'is_legacy')
  final bool isLegacy;
  final String kind;
  @JsonKey(name: 'net_total')
  final String netTotal;
  @JsonKey(includeIfNull: false)
  final String? number;

  /// not_paid | partial | paid, from the same matching; null while not in the ledger.
  @JsonKey(includeIfNull: false,name: 'payment_state')
  final String? paymentState;
  @JsonKey(includeIfNull: false,name: 'posted_at')
  final DateTime? postedAt;
  final String reason;
  @JsonKey(includeIfNull: false,name: 'source_invoice_id')
  final String? sourceInvoiceId;
  @JsonKey(includeIfNull: false,name: 'source_invoice_number')
  final String? sourceInvoiceNumber;
  final String status;
  @JsonKey(name: 'vat_total')
  final String vatTotal;

  Map<String, Object?> toJson() => _$BillingSummaryToJson(this);
}
