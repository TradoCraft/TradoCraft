// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'event_patch.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EventPatch _$EventPatchFromJson(Map<String, dynamic> json) => EventPatch(
  allDay: json['all_day'] as bool?,
  attendees: (json['attendees'] as List<dynamic>?)
      ?.map((e) => AttendeeInput.fromJson(e as Map<String, dynamic>))
      .toList(),
  clearRecord: json['clear_record'] as bool?,
  clearRrule: json['clear_rrule'] as bool?,
  description: json['description'] as String?,
  endDate: json['end_date'] == null
      ? null
      : DateTime.parse(json['end_date'] as String),
  endsAt: json['ends_at'] == null
      ? null
      : DateTime.parse(json['ends_at'] as String),
  location: json['location'] as String?,
  onlineUrl: json['online_url'] as String?,
  recordId: json['record_id'] as String?,
  recordKind: json['record_kind'] == null
      ? null
      : MeetingRecordKind.fromJson(json['record_kind'] as String),
  resourceIds: (json['resource_ids'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  rrule: json['rrule'] as String?,
  startDate: json['start_date'] == null
      ? null
      : DateTime.parse(json['start_date'] as String),
  startsAt: json['starts_at'] == null
      ? null
      : DateTime.parse(json['starts_at'] as String),
  teamIds: (json['team_ids'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  timeZone: json['time_zone'] as String?,
  title: json['title'] as String?,
  visibility: json['visibility'] == null
      ? null
      : MeetingVisibility.fromJson(json['visibility'] as String),
);

Map<String, dynamic> _$EventPatchToJson(EventPatch instance) =>
    <String, dynamic>{
      'all_day': ?instance.allDay,
      'attendees': ?instance.attendees,
      'clear_record': ?instance.clearRecord,
      'clear_rrule': ?instance.clearRrule,
      'description': ?instance.description,
      'end_date': ?instance.endDate?.toIso8601String(),
      'ends_at': ?instance.endsAt?.toIso8601String(),
      'location': ?instance.location,
      'online_url': ?instance.onlineUrl,
      'record_id': ?instance.recordId,
      'record_kind': ?instance.recordKind,
      'resource_ids': ?instance.resourceIds,
      'rrule': ?instance.rrule,
      'start_date': ?instance.startDate?.toIso8601String(),
      'starts_at': ?instance.startsAt?.toIso8601String(),
      'team_ids': ?instance.teamIds,
      'time_zone': ?instance.timeZone,
      'title': ?instance.title,
      'visibility': ?instance.visibility,
    };
