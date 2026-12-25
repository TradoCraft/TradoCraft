// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'asset_analytic.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AssetAnalytic _$AssetAnalyticFromJson(Map<String, dynamic> json) =>
    AssetAnalytic(
      analyticAccountId: json['analytic_account_id'] as String,
      code: json['code'] as String,
      dimensionId: json['dimension_id'] as String,
      name: json['name'] as String,
    );

Map<String, dynamic> _$AssetAnalyticToJson(AssetAnalytic instance) =>
    <String, dynamic>{
      'analytic_account_id': instance.analyticAccountId,
      'code': instance.code,
      'dimension_id': instance.dimensionId,
      'name': instance.name,
    };
