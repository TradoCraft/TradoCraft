// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'trial_balance_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

TrialBalanceLine _$TrialBalanceLineFromJson(Map<String, dynamic> json) =>
    TrialBalanceLine(
      accountId: json['account_id'] as String,
      closing: json['closing'] as String,
      code: json['code'] as String,
      credit: json['credit'] as String,
      debit: json['debit'] as String,
      kind: json['kind'] as String,
      name: json['name'] as String,
      opening: json['opening'] as String,
    );

Map<String, dynamic> _$TrialBalanceLineToJson(TrialBalanceLine instance) =>
    <String, dynamic>{
      'account_id': instance.accountId,
      'closing': instance.closing,
      'code': instance.code,
      'credit': instance.credit,
      'debit': instance.debit,
      'kind': instance.kind,
      'name': instance.name,
      'opening': instance.opening,
    };
