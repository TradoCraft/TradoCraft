// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'asset_category.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AssetCategory _$AssetCategoryFromJson(Map<String, dynamic> json) =>
    AssetCategory(
      active: json['active'] as bool,
      assetAccountId: json['asset_account_id'] as String,
      depreciationAccountId: json['depreciation_account_id'] as String,
      expenseAccountId: json['expense_account_id'] as String,
      id: json['id'] as String,
      lifeMonths: (json['life_months'] as num).toInt(),
      method: DepreciationMethod.fromJson(json['method'] as String),
      name: json['name'] as String,
      proration: Proration.fromJson(json['proration'] as String),
      version: (json['version'] as num).toInt(),
      decliningRate: json['declining_rate'] as String?,
      gainAccountId: json['gain_account_id'] as String?,
      lossAccountId: json['loss_account_id'] as String?,
    );

Map<String, dynamic> _$AssetCategoryToJson(AssetCategory instance) =>
    <String, dynamic>{
      'active': instance.active,
      'asset_account_id': instance.assetAccountId,
      'declining_rate': ?instance.decliningRate,
      'depreciation_account_id': instance.depreciationAccountId,
      'expense_account_id': instance.expenseAccountId,
      'gain_account_id': ?instance.gainAccountId,
      'id': instance.id,
      'life_months': instance.lifeMonths,
      'loss_account_id': ?instance.lossAccountId,
      'method': instance.method,
      'name': instance.name,
      'proration': instance.proration,
      'version': instance.version,
    };
