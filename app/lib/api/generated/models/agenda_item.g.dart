// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'agenda_item.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AgendaItem _$AgendaItemFromJson(Map<String, dynamic> json) => AgendaItem(
  allDay: json['all_day'] as bool,
  endsAt: DateTime.parse(json['ends_at'] as String),
  key: json['key'] as String,
  kind: AgendaKind.fromJson(json['kind'] as String),
  startsAt: DateTime.parse(json['starts_at'] as String),
  title: json['title'] as String,
  userId: json['user_id'] as String,
  canEdit: json['can_edit'] as bool?,
  endDate: json['end_date'] == null
      ? null
      : DateTime.parse(json['end_date'] as String),
  eventId: json['event_id'] as String?,
  linkId: json['link_id'] as String?,
  linkKind: json['link_kind'] as String?,
  linkLocation: json['link_location'] as String?,
  location: json['location'] as String?,
  recurrenceId: json['recurrence_id'] == null
      ? null
      : DateTime.parse(json['recurrence_id'] as String),
  response: json['response'] == null
      ? null
      : AttendeeResponse.fromJson(json['response'] as String),
  startDate: json['start_date'] == null
      ? null
      : DateTime.parse(json['start_date'] as String),
  subKind: json['sub_kind'] as String?,
);

Map<String, dynamic> _$AgendaItemToJson(AgendaItem instance) =>
    <String, dynamic>{
      'all_day': instance.allDay,
      'can_edit': ?instance.canEdit,
      'end_date': ?instance.endDate?.toIso8601String(),
      'ends_at': instance.endsAt.toIso8601String(),
      'event_id': ?instance.eventId,
      'key': instance.key,
      'kind': instance.kind,
      'link_id': ?instance.linkId,
      'link_kind': ?instance.linkKind,
      'link_location': ?instance.linkLocation,
      'location': ?instance.location,
      'recurrence_id': ?instance.recurrenceId?.toIso8601String(),
      'response': ?instance.response,
      'start_date': ?instance.startDate?.toIso8601String(),
      'starts_at': instance.startsAt.toIso8601String(),
      'sub_kind': ?instance.subKind,
      'title': instance.title,
      'user_id': instance.userId,
    };
