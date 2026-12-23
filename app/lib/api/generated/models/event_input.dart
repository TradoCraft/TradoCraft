// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'attendee_input.dart';
import 'meeting_record_kind.dart';
import 'meeting_visibility.dart';

part 'event_input.g.dart';

@JsonSerializable()
class EventInput {
  const EventInput({
    required this.title,
    this.allDay,
    this.attendees,
    this.clientId,
    this.description,
    this.endDate,
    this.endsAt,
    this.location,
    this.onlineUrl,
    this.recordId,
    this.recordKind,
    this.resourceIds,
    this.rrule,
    this.startDate,
    this.startsAt,
    this.teamIds,
    this.timeZone,
    this.visibility,
  });
  
  factory EventInput.fromJson(Map<String, Object?> json) => _$EventInputFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'all_day')
  final bool? allDay;

  /// The organizer is always an attendee and need not be listed.
  @JsonKey(includeIfNull: false)
  final List<AttendeeInput>? attendees;

  /// Chosen by the client; a repeated create with the same id returns the meeting that exists.
  @JsonKey(includeIfNull: false,name: 'client_id')
  final String? clientId;
  @JsonKey(includeIfNull: false)
  final String? description;
  @JsonKey(includeIfNull: false,name: 'end_date')
  final DateTime? endDate;
  @JsonKey(includeIfNull: false,name: 'ends_at')
  final DateTime? endsAt;
  @JsonKey(includeIfNull: false)
  final String? location;

  /// An `http://` or `https://` link to an online meeting.
  @JsonKey(includeIfNull: false,name: 'online_url')
  final String? onlineUrl;
  @JsonKey(includeIfNull: false,name: 'record_id')
  final String? recordId;
  @JsonKey(includeIfNull: false,name: 'record_kind')
  final MeetingRecordKind? recordKind;

  /// Rooms and other resources to book (ADR 0137); none is booked by another meeting then.
  @JsonKey(includeIfNull: false,name: 'resource_ids')
  final List<String>? resourceIds;

  /// RRULE value, e.g. `FREQ=WEEKLY;BYDAY=MO,WE;COUNT=10`.
  @JsonKey(includeIfNull: false)
  final String? rrule;

  /// All-day meetings: first and last day (the last defaults to the first).
  @JsonKey(includeIfNull: false,name: 'start_date')
  final DateTime? startDate;

  /// Timed meetings: start and end (the end is after the start).
  @JsonKey(includeIfNull: false,name: 'starts_at')
  final DateTime? startsAt;

  /// Adds every member of these teams as a required attendee.
  @JsonKey(includeIfNull: false,name: 'team_ids')
  final List<String>? teamIds;

  /// IANA zone the meeting is planned and repeats in. Defaults to the caller's zone.
  @JsonKey(includeIfNull: false,name: 'time_zone')
  final String? timeZone;
  final String title;

  /// Defaults to public.
  @JsonKey(includeIfNull: false)
  final MeetingVisibility? visibility;

  Map<String, Object?> toJson() => _$EventInputToJson(this);
}
