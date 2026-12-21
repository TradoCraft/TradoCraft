// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_dimension.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticDimension _$AnalyticDimensionFromJson(Map<String, dynamic> json) =>
    AnalyticDimension(
      active: json['active'] as bool,
      code: json['code'] as String,
      id: json['id'] as String,
      name: json['name'] as String,
    );

Map<String, dynamic> _$AnalyticDimensionToJson(AnalyticDimension instance) =>
    <String, dynamic>{
      'active': instance.active,
      'code': instance.code,
      'id': instance.id,
      'name': instance.name,
    };
