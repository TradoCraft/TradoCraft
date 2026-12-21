// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'journal_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

JournalInput _$JournalInputFromJson(Map<String, dynamic> json) => JournalInput(
  code: json['code'] as String,
  kind: json['kind'] as String,
  name: json['name'] as String,
  active: json['active'] as bool?,
  defaultAccountId: json['default_account_id'] as String?,
  version: (json['version'] as num?)?.toInt(),
);

Map<String, dynamic> _$JournalInputToJson(JournalInput instance) =>
    <String, dynamic>{
      'active': ?instance.active,
      'code': instance.code,
      'default_account_id': ?instance.defaultAccountId,
      'kind': instance.kind,
      'name': instance.name,
      'version': ?instance.version,
    };
