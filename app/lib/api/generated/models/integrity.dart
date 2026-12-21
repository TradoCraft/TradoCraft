// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'balance_difference.dart';
import 'cost_difference.dart';

part 'integrity.g.dart';

@JsonSerializable()
class Integrity {
  const Integrity({
    required this.costDifferences,
    required this.differences,
    required this.ok,
  });
  
  factory Integrity.fromJson(Map<String, Object?> json) => _$IntegrityFromJson(json);
  
  /// Products whose quantity or value in the cost projection differs from the moves and cost.
  /// adjustments.
  @JsonKey(name: 'cost_differences')
  final List<CostDifference> costDifferences;
  final List<BalanceDifference> differences;

  /// The balance table equals the sum of the ledger, and so does the cost projection.
  final bool ok;

  Map<String, Object?> toJson() => _$IntegrityToJson(this);
}
