// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'agenda_kind.dart';
import 'attendee_response.dart';

part 'agenda_item.g.dart';

/// One entry of the agenda. Everything but meetings is read-only and links to its source.
@JsonSerializable()
class AgendaItem {
  const AgendaItem({
    required this.allDay,
    required this.endsAt,
    required this.key,
    required this.kind,
    required this.startsAt,
    required this.title,
    required this.userId,
    this.canEdit,
    this.endDate,
    this.eventId,
    this.linkId,
    this.linkKind,
    this.linkLocation,
    this.location,
    this.recurrenceId,
    this.response,
    this.startDate,
    this.subKind,
  });
  
  factory AgendaItem.fromJson(Map<String, Object?> json) => _$AgendaItemFromJson(json);
  
  @JsonKey(name: 'all_day')
  final bool allDay;

  /// Meeting: the caller may change it (they organize it and may write meetings), so the.
  /// screens let them move it.
  @JsonKey(includeIfNull: false,name: 'can_edit')
  final bool? canEdit;
  @JsonKey(includeIfNull: false,name: 'end_date')
  final DateTime? endDate;

  /// Exclusive.
  @JsonKey(name: 'ends_at')
  final DateTime endsAt;

  /// Meeting: the event. Absent for the other kinds.
  @JsonKey(includeIfNull: false,name: 'event_id')
  final String? eventId;

  /// Unique within the answer: the same meeting on the agendas of two people has two keys.
  final String key;
  final AgendaKind kind;
  @JsonKey(includeIfNull: false,name: 'link_id')
  final String? linkId;

  /// The record the item belongs to: a meeting's linked record, a job (`field_job`), an.
  /// activity's record. Absent when the caller may not read it.
  @JsonKey(includeIfNull: false,name: 'link_kind')
  final String? linkKind;

  /// Where the app shows it, e.g. `/jobs/<id>`.
  @JsonKey(includeIfNull: false,name: 'link_location')
  final String? linkLocation;
  @JsonKey(includeIfNull: false)
  final String? location;

  /// Meeting of a series: the original start of this occurrence (for `?occurrence=`).
  @JsonKey(includeIfNull: false,name: 'recurrence_id')
  final DateTime? recurrenceId;

  /// The person's answer to the meeting.
  @JsonKey(includeIfNull: false)
  final AttendeeResponse? response;

  /// First and last (inclusive) day of an all-day item.
  @JsonKey(includeIfNull: false,name: 'start_date')
  final DateTime? startDate;
  @JsonKey(name: 'starts_at')
  final DateTime startsAt;

  /// Further detail by kind: job status, activity kind (`todo`, `call`, `email`, `meeting`),.
  /// absence kind (`vacation`, `sick`, `training`, `other`).
  @JsonKey(includeIfNull: false,name: 'sub_kind')
  final String? subKind;

  /// Fixed `Busy` for a private meeting seen from outside.
  final String title;

  /// Whose agenda the item is on.
  @JsonKey(name: 'user_id')
  final String userId;

  Map<String, Object?> toJson() => _$AgendaItemToJson(this);
}
