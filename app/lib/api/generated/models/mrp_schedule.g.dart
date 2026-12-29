// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mrp_schedule.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MrpSchedule _$MrpScheduleFromJson(Map<String, dynamic> json) => MrpSchedule(
  active: json['active'] as bool,
  horizonDays: (json['horizon_days'] as num).toInt(),
  timeZone: json['time_zone'] as String,
  times: (json['times'] as List<dynamic>).map((e) => e as String).toList(),
  weekdays: (json['weekdays'] as List<dynamic>)
      .map((e) => (e as num).toInt())
      .toList(),
  lastError: json['last_error'] as String?,
  lastRunAt: json['last_run_at'] == null
      ? null
      : DateTime.parse(json['last_run_at'] as String),
  nextRunAt: json['next_run_at'] == null
      ? null
      : DateTime.parse(json['next_run_at'] as String),
);

Map<String, dynamic> _$MrpScheduleToJson(MrpSchedule instance) =>
    <String, dynamic>{
      'active': instance.active,
      'horizon_days': instance.horizonDays,
      'last_error': ?instance.lastError,
      'last_run_at': ?instance.lastRunAt?.toIso8601String(),
      'next_run_at': ?instance.nextRunAt?.toIso8601String(),
      'time_zone': instance.timeZone,
      'times': instance.times,
      'weekdays': instance.weekdays,
    };
