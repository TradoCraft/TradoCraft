// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'landed_cost_basis.dart';

part 'landed_cost_summary.g.dart';

/// An invoice line spread over goods receipt lines.
@JsonSerializable()
class LandedCostSummary {
  const LandedCostSummary({
    required this.amount,
    required this.basis,
    required this.createdAt,
    required this.createdByName,
    required this.currency,
    required this.description,
    required this.id,
    this.cancelledAt,
    this.invoiceLineId,
  });
  
  factory LandedCostSummary.fromJson(Map<String, Object?> json) => _$LandedCostSummaryFromJson(json);
  
  /// In the company currency.
  final String amount;
  final LandedCostBasis basis;

  /// When it was taken back; empty while it counts.
  @JsonKey(includeIfNull: false,name: 'cancelled_at')
  final DateTime? cancelledAt;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'created_by_name')
  final String createdByName;
  final String currency;
  final String description;
  final String id;

  /// Empty when the line was replaced after the landed cost was taken back.
  @JsonKey(includeIfNull: false,name: 'invoice_line_id')
  final String? invoiceLineId;

  Map<String, Object?> toJson() => _$LandedCostSummaryToJson(this);
}
