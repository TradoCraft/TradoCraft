// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'year_close_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

YearCloseLine _$YearCloseLineFromJson(Map<String, dynamic> json) =>
    YearCloseLine(
      accountId: json['account_id'] as String,
      balance: json['balance'] as String,
      code: json['code'] as String,
      kind: json['kind'] as String,
      name: json['name'] as String,
    );

Map<String, dynamic> _$YearCloseLineToJson(YearCloseLine instance) =>
    <String, dynamic>{
      'account_id': instance.accountId,
      'balance': instance.balance,
      'code': instance.code,
      'kind': instance.kind,
      'name': instance.name,
    };
