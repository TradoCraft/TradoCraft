// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'ledger_balance_difference.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LedgerBalanceDifference _$LedgerBalanceDifferenceFromJson(
  Map<String, dynamic> json,
) => LedgerBalanceDifference(
  accountId: json['account_id'] as String,
  actualCredit: json['actual_credit'] as String,
  actualDebit: json['actual_debit'] as String,
  expectedCredit: json['expected_credit'] as String,
  expectedDebit: json['expected_debit'] as String,
  keyId: json['key_id'] as String,
  periodId: json['period_id'] as String,
);

Map<String, dynamic> _$LedgerBalanceDifferenceToJson(
  LedgerBalanceDifference instance,
) => <String, dynamic>{
  'account_id': instance.accountId,
  'actual_credit': instance.actualCredit,
  'actual_debit': instance.actualDebit,
  'expected_credit': instance.expectedCredit,
  'expected_debit': instance.expectedDebit,
  'key_id': instance.keyId,
  'period_id': instance.periodId,
};
