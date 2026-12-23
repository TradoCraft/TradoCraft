// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'calendar_event.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CalendarEvent _$CalendarEventFromJson(Map<String, dynamic> json) =>
    CalendarEvent(
      allDay: json['all_day'] as bool,
      attendees: (json['attendees'] as List<dynamic>)
          .map((e) => Attendee.fromJson(e as Map<String, dynamic>))
          .toList(),
      canEdit: json['can_edit'] as bool,
      createdAt: DateTime.parse(json['created_at'] as String),
      description: json['description'] as String,
      endsAt: DateTime.parse(json['ends_at'] as String),
      id: json['id'] as String,
      location: json['location'] as String,
      onlineUrl: json['online_url'] as String,
      organizerId: json['organizer_id'] as String,
      organizerName: json['organizer_name'] as String,
      sequence: (json['sequence'] as num).toInt(),
      startsAt: DateTime.parse(json['starts_at'] as String),
      status: EventStatus.fromJson(json['status'] as String),
      timeZone: json['time_zone'] as String,
      title: json['title'] as String,
      uid: json['uid'] as String,
      updatedAt: DateTime.parse(json['updated_at'] as String),
      visibility: MeetingVisibility.fromJson(json['visibility'] as String),
      clientId: json['client_id'] as String?,
      endDate: json['end_date'] == null
          ? null
          : DateTime.parse(json['end_date'] as String),
      myResponse: json['my_response'] == null
          ? null
          : AttendeeResponse.fromJson(json['my_response'] as String),
      recordId: json['record_id'] as String?,
      recordKind: json['record_kind'] == null
          ? null
          : MeetingRecordKind.fromJson(json['record_kind'] as String),
      recordLabel: json['record_label'] as String?,
      recordLocation: json['record_location'] as String?,
      recurrenceId: json['recurrence_id'] == null
          ? null
          : DateTime.parse(json['recurrence_id'] as String),
      resources: (json['resources'] as List<dynamic>?)
          ?.map((e) => EventResource.fromJson(e as Map<String, dynamic>))
          .toList(),
      rrule: json['rrule'] as String?,
      startDate: json['start_date'] == null
          ? null
          : DateTime.parse(json['start_date'] as String),
    );

Map<String, dynamic> _$CalendarEventToJson(CalendarEvent instance) =>
    <String, dynamic>{
      'all_day': instance.allDay,
      'attendees': instance.attendees,
      'can_edit': instance.canEdit,
      'client_id': ?instance.clientId,
      'created_at': instance.createdAt.toIso8601String(),
      'description': instance.description,
      'end_date': ?instance.endDate?.toIso8601String(),
      'ends_at': instance.endsAt.toIso8601String(),
      'id': instance.id,
      'location': instance.location,
      'my_response': ?instance.myResponse,
      'online_url': instance.onlineUrl,
      'organizer_id': instance.organizerId,
      'organizer_name': instance.organizerName,
      'record_id': ?instance.recordId,
      'record_kind': ?instance.recordKind,
      'record_label': ?instance.recordLabel,
      'record_location': ?instance.recordLocation,
      'recurrence_id': ?instance.recurrenceId?.toIso8601String(),
      'resources': ?instance.resources,
      'rrule': ?instance.rrule,
      'sequence': instance.sequence,
      'start_date': ?instance.startDate?.toIso8601String(),
      'starts_at': instance.startsAt.toIso8601String(),
      'status': instance.status,
      'time_zone': instance.timeZone,
      'title': instance.title,
      'uid': instance.uid,
      'updated_at': instance.updatedAt.toIso8601String(),
      'visibility': instance.visibility,
    };
