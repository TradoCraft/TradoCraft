// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'event_resource.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EventResource _$EventResourceFromJson(Map<String, dynamic> json) =>
    EventResource(
      id: json['id'] as String,
      kind: ResourceKind.fromJson(json['kind'] as String),
      name: json['name'] as String,
    );

Map<String, dynamic> _$EventResourceToJson(EventResource instance) =>
    <String, dynamic>{
      'id': instance.id,
      'kind': instance.kind,
      'name': instance.name,
    };
