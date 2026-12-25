// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'budget_amounts.dart';

part 'budget_report_totals.g.dart';

@JsonSerializable()
class BudgetReportTotals {
  const BudgetReportTotals({
    required this.expense,
    required this.income,
    required this.result,
  });
  
  factory BudgetReportTotals.fromJson(Map<String, Object?> json) => _$BudgetReportTotalsFromJson(json);
  
  final BudgetAmounts expense;
  final BudgetAmounts income;

  /// Income less expenses.
  final BudgetAmounts result;

  Map<String, Object?> toJson() => _$BudgetReportTotalsToJson(this);
}
