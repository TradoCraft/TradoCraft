// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'calendar_settings_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CalendarSettingsInput _$CalendarSettingsInputFromJson(
  Map<String, dynamic> json,
) => CalendarSettingsInput(
  activityReminders: json['activity_reminders'] as bool,
  emailNotifications: json['email_notifications'] as bool,
  googleSync: json['google_sync'] as bool?,
  inviteMails: json['invite_mails'] as bool?,
  microsoftSync: json['microsoft_sync'] as bool?,
  reminderMinutes: (json['reminder_minutes'] as num?)?.toInt(),
  timeZone: json['time_zone'] as String?,
);

Map<String, dynamic> _$CalendarSettingsInputToJson(
  CalendarSettingsInput instance,
) => <String, dynamic>{
  'activity_reminders': instance.activityReminders,
  'email_notifications': instance.emailNotifications,
  'google_sync': ?instance.googleSync,
  'invite_mails': ?instance.inviteMails,
  'microsoft_sync': ?instance.microsoftSync,
  'reminder_minutes': ?instance.reminderMinutes,
  'time_zone': ?instance.timeZone,
};
