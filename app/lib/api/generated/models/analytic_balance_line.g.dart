// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_balance_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticBalanceLine _$AnalyticBalanceLineFromJson(Map<String, dynamic> json) =>
    AnalyticBalanceLine(
      accountCode: json['account_code'] as String,
      accountId: json['account_id'] as String,
      accountName: json['account_name'] as String,
      analyticAccountId: json['analytic_account_id'] as String,
      analyticCode: json['analytic_code'] as String,
      analyticName: json['analytic_name'] as String,
      balance: json['balance'] as String,
      credit: json['credit'] as String,
      debit: json['debit'] as String,
    );

Map<String, dynamic> _$AnalyticBalanceLineToJson(
  AnalyticBalanceLine instance,
) => <String, dynamic>{
  'account_code': instance.accountCode,
  'account_id': instance.accountId,
  'account_name': instance.accountName,
  'analytic_account_id': instance.analyticAccountId,
  'analytic_code': instance.analyticCode,
  'analytic_name': instance.analyticName,
  'balance': instance.balance,
  'credit': instance.credit,
  'debit': instance.debit,
};
