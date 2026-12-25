// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'budget_amounts.g.dart';

@JsonSerializable()
class BudgetAmounts {
  const BudgetAmounts({
    required this.actual,
    required this.budget,
    required this.difference,
    this.percentage,
  });
  
  factory BudgetAmounts.fromJson(Map<String, Object?> json) => _$BudgetAmountsFromJson(json);
  
  final String actual;
  final String budget;

  /// actual - budget
  final String difference;

  /// The actual amount in percent of the budget; none without a budget above zero.
  @JsonKey(includeIfNull: false)
  final String? percentage;

  Map<String, Object?> toJson() => _$BudgetAmountsToJson(this);
}
