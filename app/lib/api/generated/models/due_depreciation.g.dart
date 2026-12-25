// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'due_depreciation.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DueDepreciation _$DueDepreciationFromJson(Map<String, dynamic> json) =>
    DueDepreciation(
      amount: json['amount'] as String,
      assetId: json['asset_id'] as String,
      months: (json['months'] as num).toInt(),
      name: json['name'] as String,
      number: json['number'] as String,
      until: DateTime.parse(json['until'] as String),
    );

Map<String, dynamic> _$DueDepreciationToJson(DueDepreciation instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'asset_id': instance.assetId,
      'months': instance.months,
      'name': instance.name,
      'number': instance.number,
      'until': instance.until.toIso8601String(),
    };
