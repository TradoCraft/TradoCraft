// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'statement_account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StatementAccount _$StatementAccountFromJson(Map<String, dynamic> json) =>
    StatementAccount(
      accountId: json['account_id'] as String,
      amounts: (json['amounts'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
      code: json['code'] as String,
      name: json['name'] as String,
    );

Map<String, dynamic> _$StatementAccountToJson(StatementAccount instance) =>
    <String, dynamic>{
      'account_id': instance.accountId,
      'amounts': instance.amounts,
      'code': instance.code,
      'name': instance.name,
    };
