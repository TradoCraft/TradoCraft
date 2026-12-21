// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticAccount _$AnalyticAccountFromJson(Map<String, dynamic> json) =>
    AnalyticAccount(
      active: json['active'] as bool,
      code: json['code'] as String,
      dimensionCode: json['dimension_code'] as String,
      dimensionId: json['dimension_id'] as String,
      id: json['id'] as String,
      name: json['name'] as String,
    );

Map<String, dynamic> _$AnalyticAccountToJson(AnalyticAccount instance) =>
    <String, dynamic>{
      'active': instance.active,
      'code': instance.code,
      'dimension_code': instance.dimensionCode,
      'dimension_id': instance.dimensionId,
      'id': instance.id,
      'name': instance.name,
    };
