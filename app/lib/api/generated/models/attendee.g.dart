// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'attendee.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Attendee _$AttendeeFromJson(Map<String, dynamic> json) => Attendee(
  displayName: json['display_name'] as String,
  id: json['id'] as String,
  isOrganizer: json['is_organizer'] as bool,
  response: AttendeeResponse.fromJson(json['response'] as String),
  role: AttendeeRole.fromJson(json['role'] as String),
  contactId: json['contact_id'] as String?,
  email: json['email'] as String?,
  respondedAt: json['responded_at'] == null
      ? null
      : DateTime.parse(json['responded_at'] as String),
  userId: json['user_id'] as String?,
);

Map<String, dynamic> _$AttendeeToJson(Attendee instance) => <String, dynamic>{
  'contact_id': ?instance.contactId,
  'display_name': instance.displayName,
  'email': ?instance.email,
  'id': instance.id,
  'is_organizer': instance.isOrganizer,
  'responded_at': ?instance.respondedAt?.toIso8601String(),
  'response': instance.response,
  'role': instance.role,
  'user_id': ?instance.userId,
};
