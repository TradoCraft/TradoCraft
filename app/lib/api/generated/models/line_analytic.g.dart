// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'line_analytic.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LineAnalytic _$LineAnalyticFromJson(Map<String, dynamic> json) => LineAnalytic(
  analyticAccountId: json['analytic_account_id'] as String,
  analyticCode: json['analytic_code'] as String,
  analyticName: json['analytic_name'] as String,
  dimensionCode: json['dimension_code'] as String,
  dimensionId: json['dimension_id'] as String,
);

Map<String, dynamic> _$LineAnalyticToJson(LineAnalytic instance) =>
    <String, dynamic>{
      'analytic_account_id': instance.analyticAccountId,
      'analytic_code': instance.analyticCode,
      'analytic_name': instance.analyticName,
      'dimension_code': instance.dimensionCode,
      'dimension_id': instance.dimensionId,
    };
