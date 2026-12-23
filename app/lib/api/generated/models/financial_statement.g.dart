// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'financial_statement.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FinancialStatement _$FinancialStatementFromJson(
  Map<String, dynamic> json,
) => FinancialStatement(
  columns: (json['columns'] as List<dynamic>)
      .map((e) => StatementColumn.fromJson(e as Map<String, dynamic>))
      .toList(),
  currency: json['currency'] as String,
  fiscalYearId: json['fiscal_year_id'] as String,
  kind: json['kind'] as String,
  language: json['language'] as String,
  layoutName: json['layout_name'] as String,
  lines: (json['lines'] as List<dynamic>)
      .map((e) => FinancialStatementLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  result: (json['result'] as List<dynamic>).map((e) => e as String).toList(),
  unassigned: (json['unassigned'] as List<dynamic>)
      .map((e) => StatementAccount.fromJson(e as Map<String, dynamic>))
      .toList(),
  layoutId: json['layout_id'] as String?,
);

Map<String, dynamic> _$FinancialStatementToJson(FinancialStatement instance) =>
    <String, dynamic>{
      'columns': instance.columns,
      'currency': instance.currency,
      'fiscal_year_id': instance.fiscalYearId,
      'kind': instance.kind,
      'language': instance.language,
      'layout_id': ?instance.layoutId,
      'layout_name': instance.layoutName,
      'lines': instance.lines,
      'result': instance.result,
      'unassigned': instance.unassigned,
    };
