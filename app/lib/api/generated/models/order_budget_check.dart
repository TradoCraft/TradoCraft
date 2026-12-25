// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'order_budget_value.dart';

part 'order_budget_check.g.dart';

@JsonSerializable()
class OrderBudgetCheck {
  const OrderBudgetCheck({
    required this.amount,
    required this.currency,
    required this.values,
  });
  
  factory OrderBudgetCheck.fromJson(Map<String, Object?> json) => _$OrderBudgetCheckFromJson(json);
  
  /// The net amount of the order in the company currency; zero when it has no analytic accounts,.
  /// as nothing is checked then.
  final String amount;
  final String currency;

  /// The analytic accounts of the order with a budget in the approved budget of its year;.
  /// without `accounting.read` only those that the order goes over.
  final List<OrderBudgetValue> values;

  Map<String, Object?> toJson() => _$OrderBudgetCheckToJson(this);
}
