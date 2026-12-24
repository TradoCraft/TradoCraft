// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'financial_report_name.dart';
import 'financial_report_period.dart';

part 'financial_report_spec.g.dart';

/// Which financial report to mail, and for which periods.
@JsonSerializable()
class FinancialReportSpec {
  const FinancialReportSpec({
    required this.period,
    required this.report,
    this.analyticAccountId,
    this.compare,
    this.dimensionId,
    this.layoutId,
    this.linesOnly,
  });
  
  factory FinancialReportSpec.fromJson(Map<String, Object?> json) => _$FinancialReportSpecFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'analytic_account_id')
  final String? analyticAccountId;

  /// previous_year | previous_period | periods
  @JsonKey(includeIfNull: false)
  final String? compare;
  @JsonKey(includeIfNull: false,name: 'dimension_id')
  final String? dimensionId;

  /// As for `GET /accounting/reports/{report}/export`.
  @JsonKey(includeIfNull: false,name: 'layout_id')
  final String? layoutId;
  @JsonKey(includeIfNull: false,name: 'lines_only')
  final bool? linesOnly;
  final FinancialReportPeriod period;
  final FinancialReportName report;

  Map<String, Object?> toJson() => _$FinancialReportSpecToJson(this);
}
