// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget_report_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BudgetReportLine _$BudgetReportLineFromJson(Map<String, dynamic> json) =>
    BudgetReportLine(
      accountId: json['account_id'] as String,
      amounts: BudgetAmounts.fromJson(json['amounts'] as Map<String, dynamic>),
      code: json['code'] as String,
      kind: json['kind'] as String,
      name: json['name'] as String,
    );

Map<String, dynamic> _$BudgetReportLineToJson(BudgetReportLine instance) =>
    <String, dynamic>{
      'account_id': instance.accountId,
      'amounts': instance.amounts,
      'code': instance.code,
      'kind': instance.kind,
      'name': instance.name,
    };
