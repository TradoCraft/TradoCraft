// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'attendee.dart';
import 'attendee_response.dart';
import 'event_resource.dart';
import 'event_status.dart';
import 'meeting_record_kind.dart';
import 'meeting_visibility.dart';

part 'calendar_event.g.dart';

/// A meeting (a series when `rrule` is set).
@JsonSerializable()
class CalendarEvent {
  const CalendarEvent({
    required this.allDay,
    required this.attendees,
    required this.canEdit,
    required this.createdAt,
    required this.description,
    required this.endsAt,
    required this.id,
    required this.location,
    required this.onlineUrl,
    required this.organizerId,
    required this.organizerName,
    required this.sequence,
    required this.startsAt,
    required this.status,
    required this.timeZone,
    required this.title,
    required this.uid,
    required this.updatedAt,
    required this.visibility,
    this.clientId,
    this.endDate,
    this.myResponse,
    this.recordId,
    this.recordKind,
    this.recordLabel,
    this.recordLocation,
    this.recurrenceId,
    this.resources,
    this.rrule,
    this.startDate,
  });
  
  factory CalendarEvent.fromJson(Map<String, Object?> json) => _$CalendarEventFromJson(json);
  
  @JsonKey(name: 'all_day')
  final bool allDay;
  final List<Attendee> attendees;

  /// Whether the caller may change or cancel it (the organizer).
  @JsonKey(name: 'can_edit')
  final bool canEdit;
  @JsonKey(includeIfNull: false,name: 'client_id')
  final String? clientId;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  final String description;

  /// Last day (inclusive), for an all-day meeting.
  @JsonKey(includeIfNull: false,name: 'end_date')
  final DateTime? endDate;

  /// Exclusive for an all-day meeting: local midnight after the last day.
  @JsonKey(name: 'ends_at')
  final DateTime endsAt;
  final String id;
  final String location;

  /// The caller's answer when they are invited.
  @JsonKey(includeIfNull: false,name: 'my_response')
  final AttendeeResponse? myResponse;
  @JsonKey(name: 'online_url')
  final String onlineUrl;
  @JsonKey(name: 'organizer_id')
  final String organizerId;
  @JsonKey(name: 'organizer_name')
  final String organizerName;
  @JsonKey(includeIfNull: false,name: 'record_id')
  final String? recordId;
  @JsonKey(includeIfNull: false,name: 'record_kind')
  final MeetingRecordKind? recordKind;

  /// Absent when the caller may not read records of that kind.
  @JsonKey(includeIfNull: false,name: 'record_label')
  final String? recordLabel;
  @JsonKey(includeIfNull: false,name: 'record_location')
  final String? recordLocation;

  /// Set when this is one occurrence of a series (`GET ...?occurrence=`): its original start.
  @JsonKey(includeIfNull: false,name: 'recurrence_id')
  final DateTime? recurrenceId;

  /// The rooms and other resources the meeting books (ADR 0137).
  /// Not required, so that a client also reads a meeting from an older server.
  @JsonKey(includeIfNull: false)
  final List<EventResource>? resources;

  /// RRULE value (`FREQ=WEEKLY;BYDAY=MO`), absent for a one-off meeting.
  @JsonKey(includeIfNull: false)
  final String? rrule;

  /// Raised when the time or the place changes.
  final int sequence;

  /// First day, for an all-day meeting, in `time_zone`.
  @JsonKey(includeIfNull: false,name: 'start_date')
  final DateTime? startDate;
  @JsonKey(name: 'starts_at')
  final DateTime startsAt;
  final EventStatus status;

  /// IANA zone the meeting repeats in.
  @JsonKey(name: 'time_zone')
  final String timeZone;
  final String title;

  /// The iCalendar UID.
  final String uid;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;
  final MeetingVisibility visibility;

  Map<String, Object?> toJson() => _$CalendarEventToJson(this);
}
