// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'agenda_user.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AgendaUser _$AgendaUserFromJson(Map<String, dynamic> json) => AgendaUser(
  displayName: json['display_name'] as String,
  timeZone: json['time_zone'] as String,
  userId: json['user_id'] as String,
);

Map<String, dynamic> _$AgendaUserToJson(AgendaUser instance) =>
    <String, dynamic>{
      'display_name': instance.displayName,
      'time_zone': instance.timeZone,
      'user_id': instance.userId,
    };
