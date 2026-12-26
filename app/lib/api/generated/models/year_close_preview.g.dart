// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'year_close_preview.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

YearClosePreview _$YearClosePreviewFromJson(Map<String, dynamic> json) =>
    YearClosePreview(
      currency: json['currency'] as String,
      expenses: json['expenses'] as String,
      fiscalYearId: json['fiscal_year_id'] as String,
      income: json['income'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => YearCloseLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      problems: (json['problems'] as List<dynamic>)
          .map((e) => YearCloseIssue.fromJson(e as Map<String, dynamic>))
          .toList(),
      result: json['result'] as String,
      warnings: (json['warnings'] as List<dynamic>)
          .map((e) => YearCloseIssue.fromJson(e as Map<String, dynamic>))
          .toList(),
      accountCode: json['account_code'] as String?,
      accountId: json['account_id'] as String?,
      accountName: json['account_name'] as String?,
    );

Map<String, dynamic> _$YearClosePreviewToJson(YearClosePreview instance) =>
    <String, dynamic>{
      'account_code': ?instance.accountCode,
      'account_id': ?instance.accountId,
      'account_name': ?instance.accountName,
      'currency': instance.currency,
      'expenses': instance.expenses,
      'fiscal_year_id': instance.fiscalYearId,
      'income': instance.income,
      'lines': instance.lines,
      'problems': instance.problems,
      'result': instance.result,
      'warnings': instance.warnings,
    };
