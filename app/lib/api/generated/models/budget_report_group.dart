// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'budget_report_line.dart';
import 'budget_report_totals.dart';

part 'budget_report_group.g.dart';

@JsonSerializable()
class BudgetReportGroup {
  const BudgetReportGroup({
    required this.lines,
    required this.totals,
    this.analyticAccountId,
    this.analyticName,
  });
  
  factory BudgetReportGroup.fromJson(Map<String, Object?> json) => _$BudgetReportGroupFromJson(json);
  
  /// The value of the dimension, or the analytic account asked; none for the whole company and.
  /// for what has no value.
  @JsonKey(includeIfNull: false,name: 'analytic_account_id')
  final String? analyticAccountId;
  @JsonKey(includeIfNull: false,name: 'analytic_name')
  final String? analyticName;

  /// Income before expenses, by account code.
  final List<BudgetReportLine> lines;
  final BudgetReportTotals totals;

  Map<String, Object?> toJson() => _$BudgetReportGroupToJson(this);
}
