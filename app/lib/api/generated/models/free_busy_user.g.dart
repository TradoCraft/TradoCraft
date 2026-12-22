// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'free_busy_user.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FreeBusyUser _$FreeBusyUserFromJson(Map<String, dynamic> json) => FreeBusyUser(
  busy: (json['busy'] as List<dynamic>)
      .map((e) => BusyBlock.fromJson(e as Map<String, dynamic>))
      .toList(),
  displayName: json['display_name'] as String,
  userId: json['user_id'] as String,
  outsideHours: (json['outside_hours'] as List<dynamic>?)
      ?.map((e) => BusyBlock.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$FreeBusyUserToJson(FreeBusyUser instance) =>
    <String, dynamic>{
      'busy': instance.busy,
      'display_name': instance.displayName,
      'outside_hours': ?instance.outsideHours,
      'user_id': instance.userId,
    };
