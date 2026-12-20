// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'attendee_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AttendeeInput _$AttendeeInputFromJson(Map<String, dynamic> json) =>
    AttendeeInput(
      contactId: json['contact_id'] as String?,
      email: json['email'] as String?,
      role: json['role'] == null
          ? null
          : AttendeeRole.fromJson(json['role'] as String),
      userId: json['user_id'] as String?,
    );

Map<String, dynamic> _$AttendeeInputToJson(AttendeeInput instance) =>
    <String, dynamic>{
      'contact_id': ?instance.contactId,
      'email': ?instance.email,
      'role': ?instance.role,
      'user_id': ?instance.userId,
    };
