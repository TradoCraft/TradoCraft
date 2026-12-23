// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'financial_statement_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FinancialStatementLine _$FinancialStatementLineFromJson(
  Map<String, dynamic> json,
) => FinancialStatementLine(
  accounts: (json['accounts'] as List<dynamic>)
      .map((e) => StatementAccount.fromJson(e as Map<String, dynamic>))
      .toList(),
  amounts: (json['amounts'] as List<dynamic>).map((e) => e as String).toList(),
  code: json['code'] as String,
  label: json['label'] as String,
  level: (json['level'] as num).toInt(),
  lineType: json['line_type'] as String,
);

Map<String, dynamic> _$FinancialStatementLineToJson(
  FinancialStatementLine instance,
) => <String, dynamic>{
  'accounts': instance.accounts,
  'amounts': instance.amounts,
  'code': instance.code,
  'label': instance.label,
  'level': instance.level,
  'line_type': instance.lineType,
};
