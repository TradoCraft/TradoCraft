// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'order_budget_value.g.dart';

/// What a purchase order does to the budget of one of its analytic accounts.
@JsonSerializable()
class OrderBudgetValue {
  const OrderBudgetValue({
    required this.analyticAccountId,
    required this.dimensionName,
    required this.exceededBy,
    required this.name,
    this.budget,
    this.used,
  });
  
  factory OrderBudgetValue.fromJson(Map<String, Object?> json) => _$OrderBudgetValueFromJson(json);
  
  @JsonKey(name: 'analytic_account_id')
  final String analyticAccountId;

  /// The expenses planned for the year; only with `accounting.read`.
  @JsonKey(includeIfNull: false)
  final String? budget;
  @JsonKey(name: 'dimension_name')
  final String dimensionName;

  /// By how much the order goes over what is left of the budget; zero when it does not.
  @JsonKey(name: 'exceeded_by')
  final String exceededBy;
  final String name;

  /// What was booked and ordered of it without this order; only with `accounting.read`.
  @JsonKey(includeIfNull: false)
  final String? used;

  Map<String, Object?> toJson() => _$OrderBudgetValueToJson(this);
}
