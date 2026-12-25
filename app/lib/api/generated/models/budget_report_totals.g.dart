// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget_report_totals.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BudgetReportTotals _$BudgetReportTotalsFromJson(Map<String, dynamic> json) =>
    BudgetReportTotals(
      expense: BudgetAmounts.fromJson(json['expense'] as Map<String, dynamic>),
      income: BudgetAmounts.fromJson(json['income'] as Map<String, dynamic>),
      result: BudgetAmounts.fromJson(json['result'] as Map<String, dynamic>),
    );

Map<String, dynamic> _$BudgetReportTotalsToJson(BudgetReportTotals instance) =>
    <String, dynamic>{
      'expense': instance.expense,
      'income': instance.income,
      'result': instance.result,
    };
