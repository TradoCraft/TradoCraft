// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'free_busy_resource.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FreeBusyResource _$FreeBusyResourceFromJson(Map<String, dynamic> json) =>
    FreeBusyResource(
      busy: (json['busy'] as List<dynamic>)
          .map((e) => BusyBlock.fromJson(e as Map<String, dynamic>))
          .toList(),
      name: json['name'] as String,
      resourceId: json['resource_id'] as String,
    );

Map<String, dynamic> _$FreeBusyResourceToJson(FreeBusyResource instance) =>
    <String, dynamic>{
      'busy': instance.busy,
      'name': instance.name,
      'resource_id': instance.resourceId,
    };
