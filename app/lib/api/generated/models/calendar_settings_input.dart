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
    this.reminderMinutes,
    this.timeZone,
  });
  
  factory CalendarSettingsInput.fromJson(Map<String, Object?> json) => _$CalendarSettingsInputFromJson(json);
  
  @JsonKey(name: 'activity_reminders')
  final bool activityReminders;
  @JsonKey(name: 'email_notifications')
  final bool emailNotifications;

  /// 0 to 10080 minutes; absent: no reminder mail.
  @JsonKey(includeIfNull: false,name: 'reminder_minutes')
  final int? reminderMinutes;

  /// IANA zone; absent: follow the company's.
  @JsonKey(includeIfNull: false,name: 'time_zone')
  final String? timeZone;

  Map<String, Object?> toJson() => _$CalendarSettingsInputToJson(this);
}
