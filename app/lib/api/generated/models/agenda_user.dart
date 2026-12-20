// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'agenda_user.g.dart';

@JsonSerializable()
class AgendaUser {
  const AgendaUser({
    required this.displayName,
    required this.timeZone,
    required this.userId,
  });
  
  factory AgendaUser.fromJson(Map<String, Object?> json) => _$AgendaUserFromJson(json);
  
  @JsonKey(name: 'display_name')
  final String displayName;

  /// The zone the person works in.
  @JsonKey(name: 'time_zone')
  final String timeZone;
  @JsonKey(name: 'user_id')
  final String userId;

  Map<String, Object?> toJson() => _$AgendaUserToJson(this);
}
