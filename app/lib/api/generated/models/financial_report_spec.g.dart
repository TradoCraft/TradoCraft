// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'financial_report_spec.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FinancialReportSpec _$FinancialReportSpecFromJson(Map<String, dynamic> json) =>
    FinancialReportSpec(
      period: FinancialReportPeriod.fromJson(json['period'] as String),
      report: FinancialReportName.fromJson(json['report'] as String),
      analyticAccountId: json['analytic_account_id'] as String?,
      compare: json['compare'] as String?,
      dimensionId: json['dimension_id'] as String?,
      layoutId: json['layout_id'] as String?,
      linesOnly: json['lines_only'] as bool?,
    );

Map<String, dynamic> _$FinancialReportSpecToJson(
  FinancialReportSpec instance,
) => <String, dynamic>{
  'analytic_account_id': ?instance.analyticAccountId,
  'compare': ?instance.compare,
  'dimension_id': ?instance.dimensionId,
  'layout_id': ?instance.layoutId,
  'lines_only': ?instance.linesOnly,
  'period': instance.period,
  'report': instance.report,
};
