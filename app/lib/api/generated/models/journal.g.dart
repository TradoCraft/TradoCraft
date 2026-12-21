// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'journal.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Journal _$JournalFromJson(Map<String, dynamic> json) => Journal(
  active: json['active'] as bool,
  code: json['code'] as String,
  id: json['id'] as String,
  kind: json['kind'] as String,
  name: json['name'] as String,
  version: (json['version'] as num).toInt(),
  defaultAccountId: json['default_account_id'] as String?,
);

Map<String, dynamic> _$JournalToJson(Journal instance) => <String, dynamic>{
  'active': instance.active,
  'code': instance.code,
  'default_account_id': ?instance.defaultAccountId,
  'id': instance.id,
  'kind': instance.kind,
  'name': instance.name,
  'version': instance.version,
};
