// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'attendee_role.dart';

part 'attendee_input.g.dart';

/// One invited person: give exactly one of `user_id`, `contact_id` and `email`.
@JsonSerializable()
class AttendeeInput {
  const AttendeeInput({
    this.contactId,
    this.email,
    this.role,
    this.userId,
  });
  
  factory AttendeeInput.fromJson(Map<String, Object?> json) => _$AttendeeInputFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'contact_id')
  final String? contactId;
  @JsonKey(includeIfNull: false)
  final String? email;

  /// Defaults to required.
  @JsonKey(includeIfNull: false)
  final AttendeeRole? role;
  @JsonKey(includeIfNull: false,name: 'user_id')
  final String? userId;

  Map<String, Object?> toJson() => _$AttendeeInputToJson(this);
}
