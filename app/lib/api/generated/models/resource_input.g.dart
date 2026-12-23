// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'resource_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ResourceInput _$ResourceInputFromJson(Map<String, dynamic> json) =>
    ResourceInput(
      name: json['name'] as String,
      capacity: (json['capacity'] as num?)?.toInt(),
      description: json['description'] as String?,
      kind: json['kind'] == null
          ? null
          : ResourceKind.fromJson(json['kind'] as String),
    );

Map<String, dynamic> _$ResourceInputToJson(ResourceInput instance) =>
    <String, dynamic>{
      'capacity': ?instance.capacity,
      'description': ?instance.description,
      'kind': ?instance.kind,
      'name': instance.name,
    };
