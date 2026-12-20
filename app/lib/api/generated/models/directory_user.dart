// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'directory_user.g.dart';

@JsonSerializable()
class DirectoryUser {
  const DirectoryUser({
    required this.displayName,
    required this.id,
    required this.timeZone,
  });
  
  factory DirectoryUser.fromJson(Map<String, Object?> json) => _$DirectoryUserFromJson(json);
  
  @JsonKey(name: 'display_name')
  final String displayName;
  final String id;

  /// The zone the person works in.
  @JsonKey(name: 'time_zone')
  final String timeZone;

  Map<String, Object?> toJson() => _$DirectoryUserToJson(this);
}
