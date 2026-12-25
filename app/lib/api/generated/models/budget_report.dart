// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'budget_report_group.dart';
import 'budget_report_totals.dart';

part 'budget_report.g.dart';

@JsonSerializable()
class BudgetReport {
  const BudgetReport({
    required this.budgetId,
    required this.budgetName,
    required this.budgetStatus,
    required this.currency,
    required this.fiscalYearId,
    required this.fromDate,
    required this.groups,
    required this.toDate,
    required this.totals,
    this.dimensionId,
    this.dimensionName,
  });
  
  factory BudgetReport.fromJson(Map<String, Object?> json) => _$BudgetReportFromJson(json);
  
  @JsonKey(name: 'budget_id')
  final String budgetId;
  @JsonKey(name: 'budget_name')
  final String budgetName;

  /// draft | approved
  @JsonKey(name: 'budget_status')
  final String budgetStatus;
  final String currency;
  @JsonKey(includeIfNull: false,name: 'dimension_id')
  final String? dimensionId;
  @JsonKey(includeIfNull: false,name: 'dimension_name')
  final String? dimensionName;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  @JsonKey(name: 'from_date')
  final DateTime fromDate;

  /// One, or one per value of the dimension with an amount.
  final List<BudgetReportGroup> groups;
  @JsonKey(name: 'to_date')
  final DateTime toDate;
  final BudgetReportTotals totals;

  Map<String, Object?> toJson() => _$BudgetReportToJson(this);
}
