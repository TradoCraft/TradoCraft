// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'directory_user.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DirectoryUser _$DirectoryUserFromJson(Map<String, dynamic> json) =>
    DirectoryUser(
      displayName: json['display_name'] as String,
      id: json['id'] as String,
      timeZone: json['time_zone'] as String,
    );

Map<String, dynamic> _$DirectoryUserToJson(DirectoryUser instance) =>
    <String, dynamic>{
      'display_name': instance.displayName,
      'id': instance.id,
      'time_zone': instance.timeZone,
    };
