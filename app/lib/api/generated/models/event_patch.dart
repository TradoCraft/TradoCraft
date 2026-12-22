// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'attendee_input.dart';
import 'meeting_record_kind.dart';
import 'meeting_visibility.dart';

part 'event_patch.g.dart';

/// What to change. Absent fields stay as they are. Times follow the rules of [`EventInput`]; a.
/// change of start without an end moves the end with it.
@JsonSerializable()
class EventPatch {
  const EventPatch({
    this.allDay,
    this.attendees,
    this.clearRecord,
    this.clearRrule,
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
    this.title,
    this.visibility,
  });
  
  factory EventPatch.fromJson(Map<String, Object?> json) => _$EventPatchFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'all_day')
  final bool? allDay;

  /// Replaces the invited people (the organizer stays).
  @JsonKey(includeIfNull: false)
  final List<AttendeeInput>? attendees;
  @JsonKey(includeIfNull: false,name: 'clear_record')
  final bool? clearRecord;

  /// Makes a repeating meeting a one-off.
  @JsonKey(includeIfNull: false,name: 'clear_rrule')
  final bool? clearRrule;
  @JsonKey(includeIfNull: false)
  final String? description;
  @JsonKey(includeIfNull: false,name: 'end_date')
  final DateTime? endDate;
  @JsonKey(includeIfNull: false,name: 'ends_at')
  final DateTime? endsAt;
  @JsonKey(includeIfNull: false)
  final String? location;
  @JsonKey(includeIfNull: false,name: 'online_url')
  final String? onlineUrl;
  @JsonKey(includeIfNull: false,name: 'record_id')
  final String? recordId;
  @JsonKey(includeIfNull: false,name: 'record_kind')
  final MeetingRecordKind? recordKind;

  /// Replaces the booked resources.
  @JsonKey(includeIfNull: false,name: 'resource_ids')
  final List<String>? resourceIds;
  @JsonKey(includeIfNull: false)
  final String? rrule;
  @JsonKey(includeIfNull: false,name: 'start_date')
  final DateTime? startDate;
  @JsonKey(includeIfNull: false,name: 'starts_at')
  final DateTime? startsAt;
  @JsonKey(includeIfNull: false,name: 'team_ids')
  final List<String>? teamIds;
  @JsonKey(includeIfNull: false,name: 'time_zone')
  final String? timeZone;
  @JsonKey(includeIfNull: false)
  final String? title;
  @JsonKey(includeIfNull: false)
  final MeetingVisibility? visibility;

  Map<String, Object?> toJson() => _$EventPatchToJson(this);
}
