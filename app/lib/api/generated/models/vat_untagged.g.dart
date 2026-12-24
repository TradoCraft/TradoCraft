// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'vat_untagged.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

VatUntagged _$VatUntaggedFromJson(Map<String, dynamic> json) => VatUntagged(
  accountId: json['account_id'] as String,
  balance: json['balance'] as String,
  code: json['code'] as String,
  credit: json['credit'] as String,
  debit: json['debit'] as String,
  lineCount: (json['line_count'] as num).toInt(),
  name: json['name'] as String,
);

Map<String, dynamic> _$VatUntaggedToJson(VatUntagged instance) =>
    <String, dynamic>{
      'account_id': instance.accountId,
      'balance': instance.balance,
      'code': instance.code,
      'credit': instance.credit,
      'debit': instance.debit,
      'line_count': instance.lineCount,
      'name': instance.name,
    };
