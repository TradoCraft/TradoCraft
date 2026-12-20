// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'cost_difference.g.dart';

@JsonSerializable()
class CostDifference {
  const CostDifference({
    required this.costQuantity,
    required this.costValue,
    required this.ledgerQuantity,
    required this.ledgerValue,
    required this.productId,
  });
  
  factory CostDifference.fromJson(Map<String, Object?> json) => _$CostDifferenceFromJson(json);
  
  /// What the projection holds.
  @JsonKey(name: 'cost_quantity')
  final String costQuantity;
  @JsonKey(name: 'cost_value')
  final String costValue;

  /// Sum of the ledger.
  @JsonKey(name: 'ledger_quantity')
  final String ledgerQuantity;
  @JsonKey(name: 'ledger_value')
  final String ledgerValue;
  @JsonKey(name: 'product_id')
  final String productId;

  Map<String, Object?> toJson() => _$CostDifferenceToJson(this);
}
