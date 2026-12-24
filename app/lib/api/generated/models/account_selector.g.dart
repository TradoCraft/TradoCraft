// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'account_selector.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccountSelector _$AccountSelectorFromJson(Map<String, dynamic> json) =>
    AccountSelector(
      from: json['from'] as String?,
      kind: json['kind'] as String?,
      rest: json['rest'] as bool?,
      subkind: json['subkind'] as String?,
      to: json['to'] as String?,
    );

Map<String, dynamic> _$AccountSelectorToJson(AccountSelector instance) =>
    <String, dynamic>{
      'from': ?instance.from,
      'kind': ?instance.kind,
      'rest': ?instance.rest,
      'subkind': ?instance.subkind,
      'to': ?instance.to,
    };
