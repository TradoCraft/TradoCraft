// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget_report_group.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BudgetReportGroup _$BudgetReportGroupFromJson(Map<String, dynamic> json) =>
    BudgetReportGroup(
      lines: (json['lines'] as List<dynamic>)
          .map((e) => BudgetReportLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      totals: BudgetReportTotals.fromJson(
        json['totals'] as Map<String, dynamic>,
      ),
      analyticAccountId: json['analytic_account_id'] as String?,
      analyticName: json['analytic_name'] as String?,
    );

Map<String, dynamic> _$BudgetReportGroupToJson(BudgetReportGroup instance) =>
    <String, dynamic>{
      'analytic_account_id': ?instance.analyticAccountId,
      'analytic_name': ?instance.analyticName,
      'lines': instance.lines,
      'totals': instance.totals,
    };
