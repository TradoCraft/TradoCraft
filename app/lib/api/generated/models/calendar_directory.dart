// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'directory_team.dart';
import 'directory_user.dart';

part 'calendar_directory.g.dart';

/// Whom a meeting can invite inside the company.
@JsonSerializable()
class CalendarDirectory {
  const CalendarDirectory({
    required this.teams,
    required this.users,
  });
  
  factory CalendarDirectory.fromJson(Map<String, Object?> json) => _$CalendarDirectoryFromJson(json);
  
  final List<DirectoryTeam> teams;
  final List<DirectoryUser> users;

  Map<String, Object?> toJson() => _$CalendarDirectoryToJson(this);
}
