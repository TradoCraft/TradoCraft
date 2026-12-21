// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Account _$AccountFromJson(Map<String, dynamic> json) => Account(
  active: json['active'] as bool,
  code: json['code'] as String,
  id: json['id'] as String,
  kind: json['kind'] as String,
  name: json['name'] as String,
  nameTranslations: json['name_translations'],
  reconcilable: json['reconcilable'] as bool,
  subkind: json['subkind'] as String,
  updatedAt: DateTime.parse(json['updated_at'] as String),
  used: json['used'] as bool,
  version: (json['version'] as num).toInt(),
  parentId: json['parent_id'] as String?,
);

Map<String, dynamic> _$AccountToJson(Account instance) => <String, dynamic>{
  'active': instance.active,
  'code': instance.code,
  'id': instance.id,
  'kind': instance.kind,
  'name': instance.name,
  'name_translations': instance.nameTranslations,
  'parent_id': ?instance.parentId,
  'reconcilable': instance.reconcilable,
  'subkind': instance.subkind,
  'updated_at': instance.updatedAt.toIso8601String(),
  'used': instance.used,
  'version': instance.version,
};
