// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_budget_report.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OrderBudgetReport _$OrderBudgetReportFromJson(Map<String, dynamic> json) =>
    OrderBudgetReport(
      budgetId: json['budget_id'] as String,
      budgetName: json['budget_name'] as String,
      budgetStatus: json['budget_status'] as String,
      currency: json['currency'] as String,
      dimensionId: json['dimension_id'] as String,
      dimensionName: json['dimension_name'] as String,
      fiscalYearId: json['fiscal_year_id'] as String,
      fromDate: DateTime.parse(json['from_date'] as String),
      rows: (json['rows'] as List<dynamic>)
          .map((e) => OrderBudgetRow.fromJson(e as Map<String, dynamic>))
          .toList(),
      toDate: DateTime.parse(json['to_date'] as String),
    );

Map<String, dynamic> _$OrderBudgetReportToJson(OrderBudgetReport instance) =>
    <String, dynamic>{
      'budget_id': instance.budgetId,
      'budget_name': instance.budgetName,
      'budget_status': instance.budgetStatus,
      'currency': instance.currency,
      'dimension_id': instance.dimensionId,
      'dimension_name': instance.dimensionName,
      'fiscal_year_id': instance.fiscalYearId,
      'from_date': instance.fromDate.toIso8601String(),
      'rows': instance.rows,
      'to_date': instance.toDate.toIso8601String(),
    };
