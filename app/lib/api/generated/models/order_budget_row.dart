// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'order_budget_row.g.dart';

/// A cost centre, project or other analytic account. Amounts are in the company currency.
@JsonSerializable()
class OrderBudgetRow {
  const OrderBudgetRow({
    required this.actual,
    required this.analyticAccountId,
    required this.available,
    required this.budget,
    required this.name,
    required this.open,
    required this.received,
  });
  
  factory OrderBudgetRow.fromJson(Map<String, Object?> json) => _$OrderBudgetRowFromJson(json);
  
  /// The expenses booked in the year.
  final String actual;
  @JsonKey(name: 'analytic_account_id')
  final String analyticAccountId;

  /// budget - actual - received - open
  final String available;

  /// The expenses planned for the year.
  final String budget;
  final String name;

  /// What is still to be received of those orders.
  final String open;

  /// Goods received of the purchase orders of the year, at the prices of the order without VAT.
  final String received;

  Map<String, Object?> toJson() => _$OrderBudgetRowToJson(this);
}
