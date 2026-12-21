// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'account_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccountInput _$AccountInputFromJson(Map<String, dynamic> json) => AccountInput(
  code: json['code'] as String,
  kind: json['kind'] as String,
  name: json['name'] as String,
  active: json['active'] as bool?,
  nameTranslations: (json['name_translations'] as Map<String, dynamic>?)?.map(
    (k, e) => MapEntry(k, e as String),
  ),
  parentId: json['parent_id'] as String?,
  reconcilable: json['reconcilable'] as bool?,
  subkind: json['subkind'] as String?,
  version: (json['version'] as num?)?.toInt(),
);

Map<String, dynamic> _$AccountInputToJson(AccountInput instance) =>
    <String, dynamic>{
      'active': ?instance.active,
      'code': instance.code,
      'kind': instance.kind,
      'name': instance.name,
      'name_translations': ?instance.nameTranslations,
      'parent_id': ?instance.parentId,
      'reconcilable': ?instance.reconcilable,
      'subkind': ?instance.subkind,
      'version': ?instance.version,
    };
