// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_account_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticAccountInput _$AnalyticAccountInputFromJson(
  Map<String, dynamic> json,
) => AnalyticAccountInput(
  code: json['code'] as String,
  dimensionId: json['dimension_id'] as String,
  name: json['name'] as String,
  active: json['active'] as bool?,
);

Map<String, dynamic> _$AnalyticAccountInputToJson(
  AnalyticAccountInput instance,
) => <String, dynamic>{
  'active': ?instance.active,
  'code': instance.code,
  'dimension_id': instance.dimensionId,
  'name': instance.name,
};
