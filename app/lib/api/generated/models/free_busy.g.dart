// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'free_busy.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FreeBusy _$FreeBusyFromJson(Map<String, dynamic> json) => FreeBusy(
  from: DateTime.parse(json['from'] as String),
  to: DateTime.parse(json['to'] as String),
  users: (json['users'] as List<dynamic>)
      .map((e) => FreeBusyUser.fromJson(e as Map<String, dynamic>))
      .toList(),
  resources: (json['resources'] as List<dynamic>?)
      ?.map((e) => FreeBusyResource.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$FreeBusyToJson(FreeBusy instance) => <String, dynamic>{
  'from': instance.from.toIso8601String(),
  'resources': ?instance.resources,
  'to': instance.to.toIso8601String(),
  'users': instance.users,
};
