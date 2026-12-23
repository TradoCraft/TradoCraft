// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'run_item.g.dart';

@JsonSerializable()
class RunItem {
  const RunItem({
    required this.amount,
    required this.dueDate,
    required this.invoiceId,
    required this.invoiceNumber,
    required this.kind,
    required this.lineId,
    required this.supplierInvoiceNumber,
  });
  
  factory RunItem.fromJson(Map<String, Object?> json) => _$RunItemFromJson(json);
  
  /// Paid for an invoice; negative for a credit note it deducts.
  final String amount;
  @JsonKey(name: 'due_date')
  final DateTime dueDate;
  @JsonKey(name: 'invoice_id')
  final String invoiceId;
  @JsonKey(name: 'invoice_number')
  final String invoiceNumber;

  /// invoice | credit_note
  final String kind;

  /// The payable line in the ledger.
  @JsonKey(name: 'line_id')
  final String lineId;
  @JsonKey(name: 'supplier_invoice_number')
  final String supplierInvoiceNumber;

  Map<String, Object?> toJson() => _$RunItemToJson(this);
}
