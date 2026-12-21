// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'calendar_settings.g.dart';

@JsonSerializable()
class CalendarSettings {
  const CalendarSettings({
    required this.activityReminders,
    required this.companyTimeZone,
    required this.effectiveTimeZone,
    required this.emailNotifications,
    required this.googleAvailable,
    required this.googleSync,
    required this.inviteMails,
    required this.microsoftAvailable,
    required this.microsoftSync,
    this.reminderMinutes,
    this.timeZone,
  });
  
  factory CalendarSettings.fromJson(Map<String, Object?> json) => _$CalendarSettingsFromJson(json);
  
  /// One mail when an activity assigned to the caller is due or overdue.
  @JsonKey(name: 'activity_reminders')
  final bool activityReminders;
  @JsonKey(name: 'company_time_zone')
  final String companyTimeZone;

  /// The zone in force for the caller.
  @JsonKey(name: 'effective_time_zone')
  final String effectiveTimeZone;

  /// Mail when a meeting one is invited to is created, moved or cancelled.
  @JsonKey(name: 'email_notifications')
  final bool emailNotifications;

  /// Whether the company has connected Google, so that the sync can be switched on.
  @JsonKey(name: 'google_available')
  final bool googleAvailable;

  /// Meetings the caller organizes go to their Google calendar (that of their e-mail address in TradoCraft),.
  /// and Google sends the invitations (ADR 0130). Off until switched on; not with Microsoft 365.
  @JsonKey(name: 'google_sync')
  final bool googleSync;

  /// Invitations and changes come as a real invitation with an iCalendar file (which a.
  /// calendar program adds and answers) instead of the plain notice. Off until switched on.
  @JsonKey(name: 'invite_mails')
  final bool inviteMails;

  /// Whether the company has connected Microsoft 365, so that the sync can be switched on.
  @JsonKey(name: 'microsoft_available')
  final bool microsoftAvailable;

  /// Meetings the caller organizes go to their Microsoft 365 calendar (that of their e-mail.
  /// address in TradoCraft), and Exchange sends the invitations (ADR 0128). Off until switched on.
  @JsonKey(name: 'microsoft_sync')
  final bool microsoftSync;

  /// Minutes before a meeting that a reminder mail is sent; absent when switched off.
  /// 15 until the caller saves their settings.
  @JsonKey(includeIfNull: false,name: 'reminder_minutes')
  final int? reminderMinutes;

  /// The caller's own zone; absent when they follow the company's.
  @JsonKey(includeIfNull: false,name: 'time_zone')
  final String? timeZone;

  Map<String, Object?> toJson() => _$CalendarSettingsToJson(this);
}
