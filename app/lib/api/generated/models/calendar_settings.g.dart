// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'calendar_settings.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CalendarSettings _$CalendarSettingsFromJson(Map<String, dynamic> json) =>
    CalendarSettings(
      activityReminders: json['activity_reminders'] as bool,
      companyTimeZone: json['company_time_zone'] as String,
      effectiveTimeZone: json['effective_time_zone'] as String,
      emailNotifications: json['email_notifications'] as bool,
      googleAvailable: json['google_available'] as bool,
      googleSync: json['google_sync'] as bool,
      inviteMails: json['invite_mails'] as bool,
      microsoftAvailable: json['microsoft_available'] as bool,
      microsoftSync: json['microsoft_sync'] as bool,
      reminderMinutes: (json['reminder_minutes'] as num?)?.toInt(),
      timeZone: json['time_zone'] as String?,
    );

Map<String, dynamic> _$CalendarSettingsToJson(CalendarSettings instance) =>
    <String, dynamic>{
      'activity_reminders': instance.activityReminders,
      'company_time_zone': instance.companyTimeZone,
      'effective_time_zone': instance.effectiveTimeZone,
      'email_notifications': instance.emailNotifications,
      'google_available': instance.googleAvailable,
      'google_sync': instance.googleSync,
      'invite_mails': instance.inviteMails,
      'microsoft_available': instance.microsoftAvailable,
      'microsoft_sync': instance.microsoftSync,
      'reminder_minutes': ?instance.reminderMinutes,
      'time_zone': ?instance.timeZone,
    };
