// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'asset_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AssetInput _$AssetInputFromJson(Map<String, dynamic> json) => AssetInput(
  categoryId: json['category_id'] as String,
  lifeMonths: (json['life_months'] as num).toInt(),
  method: DepreciationMethod.fromJson(json['method'] as String),
  name: json['name'] as String,
  proration: Proration.fromJson(json['proration'] as String),
  startDate: DateTime.parse(json['start_date'] as String),
  value: json['value'] as String,
  analytics: (json['analytics'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  decliningRate: json['declining_rate'] as String?,
  fromAccountId: json['from_account_id'] as String?,
  notes: json['notes'] as String?,
  priorDepreciation: json['prior_depreciation'] as String?,
  priorUntil: json['prior_until'] == null
      ? null
      : DateTime.parse(json['prior_until'] as String),
  salvageValue: json['salvage_value'] as String?,
  version: (json['version'] as num?)?.toInt(),
);

Map<String, dynamic> _$AssetInputToJson(AssetInput instance) =>
    <String, dynamic>{
      'analytics': ?instance.analytics,
      'category_id': instance.categoryId,
      'declining_rate': ?instance.decliningRate,
      'from_account_id': ?instance.fromAccountId,
      'life_months': instance.lifeMonths,
      'method': instance.method,
      'name': instance.name,
      'notes': ?instance.notes,
      'prior_depreciation': ?instance.priorDepreciation,
      'prior_until': ?instance.priorUntil?.toIso8601String(),
      'proration': instance.proration,
      'salvage_value': ?instance.salvageValue,
      'start_date': instance.startDate.toIso8601String(),
      'value': instance.value,
      'version': ?instance.version,
    };
