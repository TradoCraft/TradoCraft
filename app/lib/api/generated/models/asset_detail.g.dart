// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'asset_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AssetDetail _$AssetDetailFromJson(Map<String, dynamic> json) => AssetDetail(
  assetAccountId: json['asset_account_id'] as String,
  bookValue: json['book_value'] as String,
  categoryId: json['category_id'] as String,
  categoryName: json['category_name'] as String,
  depreciated: json['depreciated'] as String,
  depreciationAccountId: json['depreciation_account_id'] as String,
  expenseAccountId: json['expense_account_id'] as String,
  id: json['id'] as String,
  lifeMonths: (json['life_months'] as num).toInt(),
  method: DepreciationMethod.fromJson(json['method'] as String),
  name: json['name'] as String,
  notes: json['notes'] as String,
  number: json['number'] as String,
  priorDepreciation: json['prior_depreciation'] as String,
  proration: Proration.fromJson(json['proration'] as String),
  salvageValue: json['salvage_value'] as String,
  startDate: DateTime.parse(json['start_date'] as String),
  status: json['status'] as String,
  value: json['value'] as String,
  version: (json['version'] as num).toInt(),
  analytics: (json['analytics'] as List<dynamic>)
      .map((e) => AssetAnalytic.fromJson(e as Map<String, dynamic>))
      .toList(),
  planned: (json['planned'] as List<dynamic>)
      .map((e) => PlannedDepreciation.fromJson(e as Map<String, dynamic>))
      .toList(),
  posted: (json['posted'] as List<dynamic>)
      .map((e) => PostedDepreciation.fromJson(e as Map<String, dynamic>))
      .toList(),
  acquisitionEntryId: json['acquisition_entry_id'] as String?,
  decliningRate: json['declining_rate'] as String?,
  depreciatedUntil: json['depreciated_until'] == null
      ? null
      : DateTime.parse(json['depreciated_until'] as String),
  fromAccountId: json['from_account_id'] as String?,
  priorUntil: json['prior_until'] == null
      ? null
      : DateTime.parse(json['prior_until'] as String),
  sourceId: json['source_id'] as String?,
  sourceLineId: json['source_line_id'] as String?,
  sourceType: json['source_type'] as String?,
  disposal: json['disposal'] == null
      ? null
      : AssetDisposal.fromJson(json['disposal'] as Map<String, dynamic>),
);

Map<String, dynamic> _$AssetDetailToJson(AssetDetail instance) =>
    <String, dynamic>{
      'acquisition_entry_id': ?instance.acquisitionEntryId,
      'asset_account_id': instance.assetAccountId,
      'book_value': instance.bookValue,
      'category_id': instance.categoryId,
      'category_name': instance.categoryName,
      'declining_rate': ?instance.decliningRate,
      'depreciated': instance.depreciated,
      'depreciated_until': ?instance.depreciatedUntil?.toIso8601String(),
      'depreciation_account_id': instance.depreciationAccountId,
      'expense_account_id': instance.expenseAccountId,
      'from_account_id': ?instance.fromAccountId,
      'id': instance.id,
      'life_months': instance.lifeMonths,
      'method': instance.method,
      'name': instance.name,
      'notes': instance.notes,
      'number': instance.number,
      'prior_depreciation': instance.priorDepreciation,
      'prior_until': ?instance.priorUntil?.toIso8601String(),
      'proration': instance.proration,
      'salvage_value': instance.salvageValue,
      'source_id': ?instance.sourceId,
      'source_line_id': ?instance.sourceLineId,
      'source_type': ?instance.sourceType,
      'start_date': instance.startDate.toIso8601String(),
      'status': instance.status,
      'value': instance.value,
      'version': instance.version,
      'analytics': instance.analytics,
      'disposal': ?instance.disposal,
      'planned': instance.planned,
      'posted': instance.posted,
    };
