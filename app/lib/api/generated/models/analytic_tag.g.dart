// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_tag.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticTag _$AnalyticTagFromJson(Map<String, dynamic> json) => AnalyticTag(
  analyticAccountId: json['analytic_account_id'] as String,
  code: json['code'] as String,
  dimensionId: json['dimension_id'] as String,
  dimensionName: json['dimension_name'] as String,
  name: json['name'] as String,
);

Map<String, dynamic> _$AnalyticTagToJson(AnalyticTag instance) =>
    <String, dynamic>{
      'analytic_account_id': instance.analyticAccountId,
      'code': instance.code,
      'dimension_id': instance.dimensionId,
      'dimension_name': instance.dimensionName,
      'name': instance.name,
    };
