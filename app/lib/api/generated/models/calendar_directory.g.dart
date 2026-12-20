// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'calendar_directory.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CalendarDirectory _$CalendarDirectoryFromJson(Map<String, dynamic> json) =>
    CalendarDirectory(
      teams: (json['teams'] as List<dynamic>)
          .map((e) => DirectoryTeam.fromJson(e as Map<String, dynamic>))
          .toList(),
      users: (json['users'] as List<dynamic>)
          .map((e) => DirectoryUser.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$CalendarDirectoryToJson(CalendarDirectory instance) =>
    <String, dynamic>{'teams': instance.teams, 'users': instance.users};
