// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_dimension_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticDimensionInput _$AnalyticDimensionInputFromJson(
  Map<String, dynamic> json,
) => AnalyticDimensionInput(
  code: json['code'] as String,
  name: json['name'] as String,
  active: json['active'] as bool?,
);

Map<String, dynamic> _$AnalyticDimensionInputToJson(
  AnalyticDimensionInput instance,
) => <String, dynamic>{
  'active': ?instance.active,
  'code': instance.code,
  'name': instance.name,
};
