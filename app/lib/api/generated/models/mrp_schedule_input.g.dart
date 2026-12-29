// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mrp_schedule_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MrpScheduleInput _$MrpScheduleInputFromJson(Map<String, dynamic> json) =>
    MrpScheduleInput(
      active: json['active'] as bool,
      horizonDays: (json['horizon_days'] as num).toInt(),
      times: (json['times'] as List<dynamic>).map((e) => e as String).toList(),
      weekdays: (json['weekdays'] as List<dynamic>)
          .map((e) => (e as num).toInt())
          .toList(),
    );

Map<String, dynamic> _$MrpScheduleInputToJson(MrpScheduleInput instance) =>
    <String, dynamic>{
      'active': instance.active,
      'horizon_days': instance.horizonDays,
      'times': instance.times,
      'weekdays': instance.weekdays,
    };
