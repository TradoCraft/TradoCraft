// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'calendar_resource.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CalendarResource _$CalendarResourceFromJson(Map<String, dynamic> json) =>
    CalendarResource(
      active: json['active'] as bool,
      description: json['description'] as String,
      id: json['id'] as String,
      kind: ResourceKind.fromJson(json['kind'] as String),
      name: json['name'] as String,
      capacity: (json['capacity'] as num?)?.toInt(),
    );

Map<String, dynamic> _$CalendarResourceToJson(CalendarResource instance) =>
    <String, dynamic>{
      'active': instance.active,
      'capacity': ?instance.capacity,
      'description': instance.description,
      'id': instance.id,
      'kind': instance.kind,
      'name': instance.name,
    };
