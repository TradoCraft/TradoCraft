// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'aged_account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AgedAccount _$AgedAccountFromJson(Map<String, dynamic> json) => AgedAccount(
  accountId: json['account_id'] as String,
  balance: json['balance'] as String,
  code: json['code'] as String,
  name: json['name'] as String,
  open: json['open'] as String,
);

Map<String, dynamic> _$AgedAccountToJson(AgedAccount instance) =>
    <String, dynamic>{
      'account_id': instance.accountId,
      'balance': instance.balance,
      'code': instance.code,
      'name': instance.name,
      'open': instance.open,
    };
