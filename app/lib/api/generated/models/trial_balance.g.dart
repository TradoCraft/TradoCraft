// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'trial_balance.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

TrialBalance _$TrialBalanceFromJson(Map<String, dynamic> json) => TrialBalance(
  currency: json['currency'] as String,
  fiscalYearId: json['fiscal_year_id'] as String,
  fromDate: DateTime.parse(json['from_date'] as String),
  lines: (json['lines'] as List<dynamic>)
      .map((e) => TrialBalanceLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  toDate: DateTime.parse(json['to_date'] as String),
  totalCredit: json['total_credit'] as String,
  totalDebit: json['total_debit'] as String,
);

Map<String, dynamic> _$TrialBalanceToJson(TrialBalance instance) =>
    <String, dynamic>{
      'currency': instance.currency,
      'fiscal_year_id': instance.fiscalYearId,
      'from_date': instance.fromDate.toIso8601String(),
      'lines': instance.lines,
      'to_date': instance.toDate.toIso8601String(),
      'total_credit': instance.totalCredit,
      'total_debit': instance.totalDebit,
    };
