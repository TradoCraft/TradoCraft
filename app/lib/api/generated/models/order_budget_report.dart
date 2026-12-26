// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'order_budget_row.dart';

part 'order_budget_report.g.dart';

@JsonSerializable()
class OrderBudgetReport {
  const OrderBudgetReport({
    required this.budgetId,
    required this.budgetName,
    required this.budgetStatus,
    required this.currency,
    required this.dimensionId,
    required this.dimensionName,
    required this.fiscalYearId,
    required this.fromDate,
    required this.rows,
    required this.toDate,
  });
  
  factory OrderBudgetReport.fromJson(Map<String, Object?> json) => _$OrderBudgetReportFromJson(json);
  
  @JsonKey(name: 'budget_id')
  final String budgetId;
  @JsonKey(name: 'budget_name')
  final String budgetName;

  /// draft | approved
  @JsonKey(name: 'budget_status')
  final String budgetStatus;
  final String currency;
  @JsonKey(name: 'dimension_id')
  final String dimensionId;
  @JsonKey(name: 'dimension_name')
  final String dimensionName;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  @JsonKey(name: 'from_date')
  final DateTime fromDate;

  /// The values with a budget, an expense or an order, by code.
  final List<OrderBudgetRow> rows;
  @JsonKey(name: 'to_date')
  final DateTime toDate;

  Map<String, Object?> toJson() => _$OrderBudgetReportToJson(this);
}
