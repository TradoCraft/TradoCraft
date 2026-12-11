// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mrp_run_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MrpRunInput _$MrpRunInputFromJson(Map<String, dynamic> json) => MrpRunInput(
  horizonDays: (json['horizon_days'] as num?)?.toInt(),
  mode: json['mode'] == null ? null : RunMode.fromJson(json['mode'] as String),
);

Map<String, dynamic> _$MrpRunInputToJson(MrpRunInput instance) =>
    <String, dynamic>{
      'horizon_days': ?instance.horizonDays,
      'mode': ?instance.mode,
    };
