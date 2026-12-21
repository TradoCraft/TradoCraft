// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'calendar_settings_input.g.dart';

@JsonSerializable()
class CalendarSettingsInput {
  const CalendarSettingsInput({
    required this.activityReminders,
    required this.emailNotifications,
    this.googleSync,
    this.inviteMails,
    this.microsoftSync,
    this.reminderMinutes,
    this.timeZone,
  });
  
  factory CalendarSettingsInput.fromJson(Map<String, Object?> json) => _$CalendarSettingsInputFromJson(json);
  
  @JsonKey(name: 'activity_reminders')
  final bool activityReminders;
  @JsonKey(name: 'email_notifications')
  final bool emailNotifications;

  /// Absent: keep the current choice. Can only be switched on while the company's Google.
  /// connection is in force, and not together with Microsoft 365.
  @JsonKey(includeIfNull: false,name: 'google_sync')
  final bool? googleSync;

  /// Absent: keep the current choice (off for someone who never chose).
  @JsonKey(includeIfNull: false,name: 'invite_mails')
  final bool? inviteMails;

  /// Absent: keep the current choice. Can only be switched on while the company's Microsoft.
  /// 365 connection is in force.
  @JsonKey(includeIfNull: false,name: 'microsoft_sync')
  final bool? microsoftSync;

  /// 0 to 10080 minutes; absent: no reminder mail.
  @JsonKey(includeIfNull: false,name: 'reminder_minutes')
  final int? reminderMinutes;

  /// IANA zone; absent: follow the company's.
  @JsonKey(includeIfNull: false,name: 'time_zone')
  final String? timeZone;

  Map<String, Object?> toJson() => _$CalendarSettingsInputToJson(this);
}
