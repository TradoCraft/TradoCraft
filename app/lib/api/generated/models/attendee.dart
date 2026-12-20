// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'attendee_response.dart';
import 'attendee_role.dart';

part 'attendee.g.dart';

@JsonSerializable()
class Attendee {
  const Attendee({
    required this.displayName,
    required this.id,
    required this.isOrganizer,
    required this.response,
    required this.role,
    this.contactId,
    this.email,
    this.respondedAt,
    this.userId,
  });
  
  factory Attendee.fromJson(Map<String, Object?> json) => _$AttendeeFromJson(json);
  
  /// A contact of a customer.
  @JsonKey(includeIfNull: false,name: 'contact_id')
  final String? contactId;
  @JsonKey(name: 'display_name')
  final String displayName;

  /// A free e-mail address (outside people without a contact record).
  @JsonKey(includeIfNull: false)
  final String? email;
  final String id;
  @JsonKey(name: 'is_organizer')
  final bool isOrganizer;
  @JsonKey(includeIfNull: false,name: 'responded_at')
  final DateTime? respondedAt;
  final AttendeeResponse response;
  final AttendeeRole role;

  /// A colleague.
  @JsonKey(includeIfNull: false,name: 'user_id')
  final String? userId;

  Map<String, Object?> toJson() => _$AttendeeToJson(this);
}
