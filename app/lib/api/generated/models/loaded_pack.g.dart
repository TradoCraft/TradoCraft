// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'loaded_pack.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LoadedPack _$LoadedPackFromJson(Map<String, dynamic> json) => LoadedPack(
  code: json['code'] as String,
  created: (json['created'] as num).toInt(),
  id: json['id'] as String,
  loadedAt: DateTime.parse(json['loaded_at'] as String),
  name: json['name'] as String,
  unchanged: (json['unchanged'] as num).toInt(),
  updated: (json['updated'] as num).toInt(),
  version: json['version'] as String,
  loadedBy: json['loaded_by'] as String?,
);

Map<String, dynamic> _$LoadedPackToJson(LoadedPack instance) =>
    <String, dynamic>{
      'code': instance.code,
      'created': instance.created,
      'id': instance.id,
      'loaded_at': instance.loadedAt.toIso8601String(),
      'loaded_by': ?instance.loadedBy,
      'name': instance.name,
      'unchanged': instance.unchanged,
      'updated': instance.updated,
      'version': instance.version,
    };
