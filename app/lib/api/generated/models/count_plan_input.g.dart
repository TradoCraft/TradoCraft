// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'count_plan_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CountPlanInput _$CountPlanInputFromJson(Map<String, dynamic> json) =>
    CountPlanInput(
      aDays: (json['a_days'] as num).toInt(),
      aShare: json['a_share'] as String,
      active: json['active'] as bool,
      bDays: (json['b_days'] as num).toInt(),
      bShare: json['b_share'] as String,
      cDays: (json['c_days'] as num).toInt(),
      periodMonths: (json['period_months'] as num).toInt(),
      tolerancePercent: json['tolerance_percent'] as String?,
      toleranceValue: json['tolerance_value'] as String?,
    );

Map<String, dynamic> _$CountPlanInputToJson(CountPlanInput instance) =>
    <String, dynamic>{
      'a_days': instance.aDays,
      'a_share': instance.aShare,
      'active': instance.active,
      'b_days': instance.bDays,
      'b_share': instance.bShare,
      'c_days': instance.cDays,
      'period_months': instance.periodMonths,
      'tolerance_percent': ?instance.tolerancePercent,
      'tolerance_value': ?instance.toleranceValue,
    };
