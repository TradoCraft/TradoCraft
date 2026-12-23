// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'resource_patch.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ResourcePatch _$ResourcePatchFromJson(Map<String, dynamic> json) =>
    ResourcePatch(
      active: json['active'] as bool?,
      capacity: (json['capacity'] as num?)?.toInt(),
      clearCapacity: json['clear_capacity'] as bool?,
      description: json['description'] as String?,
      kind: json['kind'] == null
          ? null
          : ResourceKind.fromJson(json['kind'] as String),
      name: json['name'] as String?,
    );

Map<String, dynamic> _$ResourcePatchToJson(ResourcePatch instance) =>
    <String, dynamic>{
      'active': ?instance.active,
      'capacity': ?instance.capacity,
      'clear_capacity': ?instance.clearCapacity,
      'description': ?instance.description,
      'kind': ?instance.kind,
      'name': ?instance.name,
    };
