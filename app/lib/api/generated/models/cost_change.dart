// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'cost_change.g.dart';

/// Something that changed the value of the stock of a product: goods that came into the stock, a.
/// reversal, or an invoice price or landed costs booked later.
@JsonSerializable()
class CostChange {
  const CostChange({
    required this.amount,
    required this.note,
    required this.occurredAt,
    required this.priceDifference,
    required this.quantity,
    required this.reason,
    required this.seq,
    this.averageAfter,
    this.averageBefore,
    this.createdByName,
    this.documentId,
    this.documentNumber,
    this.documentType,
  });
  
  factory CostChange.fromJson(Map<String, Object?> json) => _$CostChangeFromJson(json);
  
  /// What was added to the stock value, in the company currency.
  final String amount;

  /// The average cost after; empty without stock.
  @JsonKey(includeIfNull: false,name: 'average_after')
  final String? averageAfter;

  /// The average cost before; empty without stock.
  @JsonKey(includeIfNull: false,name: 'average_before')
  final String? averageBefore;
  @JsonKey(includeIfNull: false,name: 'created_by_name')
  final String? createdByName;
  @JsonKey(includeIfNull: false,name: 'document_id')
  final String? documentId;

  /// The number of the goods receipt or of the supplier invoice.
  @JsonKey(includeIfNull: false,name: 'document_number')
  final String? documentNumber;

  /// The document behind it: `purchase_order` (with `purchasing.read`) or `supplier_invoice`.
  /// (with `finance.read`).
  @JsonKey(includeIfNull: false,name: 'document_type')
  final String? documentType;
  final String note;
  @JsonKey(name: 'occurred_at')
  final DateTime occurredAt;

  /// The part of an invoice price or landed cost for goods that had left the stock already.
  @JsonKey(name: 'price_difference')
  final String priceDifference;

  /// What came into the stock (negative: what left it again); zero when only the value changed.
  final String quantity;

  /// The reason of the stock move, or `opening`, `invoice_price` or `landed_cost`.
  final String reason;

  /// Position in the ledger; newest first by this number.
  final int seq;

  Map<String, Object?> toJson() => _$CostChangeToJson(this);
}
