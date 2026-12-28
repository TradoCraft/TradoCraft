// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'count_plan.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CountPlan _$CountPlanFromJson(Map<String, dynamic> json) => CountPlan(
  aDays: (json['a_days'] as num).toInt(),
  aShare: json['a_share'] as String,
  active: json['active'] as bool,
  bDays: (json['b_days'] as num).toInt(),
  bShare: json['b_share'] as String,
  cDays: (json['c_days'] as num).toInt(),
  classes: (json['classes'] as List<dynamic>)
      .map((e) => CountPlanClass.fromJson(e as Map<String, dynamic>))
      .toList(),
  configured: json['configured'] as bool,
  olderShare: json['older_share'] as String,
  periodMonths: (json['period_months'] as num).toInt(),
  unknownProducts: (json['unknown_products'] as num).toInt(),
  warehouseId: json['warehouse_id'] as String,
  classifiedOn: json['classified_on'] == null
      ? null
      : DateTime.parse(json['classified_on'] as String),
  openCountId: json['open_count_id'] as String?,
  openCountNumber: json['open_count_number'] as String?,
  tolerancePercent: json['tolerance_percent'] as String?,
  toleranceValue: json['tolerance_value'] as String?,
  updatedAt: json['updated_at'] == null
      ? null
      : DateTime.parse(json['updated_at'] as String),
);

Map<String, dynamic> _$CountPlanToJson(CountPlan instance) => <String, dynamic>{
  'a_days': instance.aDays,
  'a_share': instance.aShare,
  'active': instance.active,
  'b_days': instance.bDays,
  'b_share': instance.bShare,
  'c_days': instance.cDays,
  'classes': instance.classes,
  'classified_on': ?instance.classifiedOn?.toIso8601String(),
  'configured': instance.configured,
  'older_share': instance.olderShare,
  'open_count_id': ?instance.openCountId,
  'open_count_number': ?instance.openCountNumber,
  'period_months': instance.periodMonths,
  'tolerance_percent': ?instance.tolerancePercent,
  'tolerance_value': ?instance.toleranceValue,
  'unknown_products': instance.unknownProducts,
  'updated_at': ?instance.updatedAt?.toIso8601String(),
  'warehouse_id': instance.warehouseId,
};
