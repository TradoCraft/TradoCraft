// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'account_ledger.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccountLedger _$AccountLedgerFromJson(Map<String, dynamic> json) =>
    AccountLedger(
      accountId: json['account_id'] as String,
      closing: json['closing'] as String,
      code: json['code'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => AccountLedgerLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      name: json['name'] as String,
      opening: json['opening'] as String,
      truncated: json['truncated'] as bool,
    );

Map<String, dynamic> _$AccountLedgerToJson(AccountLedger instance) =>
    <String, dynamic>{
      'account_id': instance.accountId,
      'closing': instance.closing,
      'code': instance.code,
      'lines': instance.lines,
      'name': instance.name,
      'opening': instance.opening,
      'truncated': instance.truncated,
    };
