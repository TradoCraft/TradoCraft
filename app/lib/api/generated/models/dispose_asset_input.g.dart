// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'dispose_asset_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DisposeAssetInput _$DisposeAssetInputFromJson(Map<String, dynamic> json) =>
    DisposeAssetInput(
      disposedOn: DateTime.parse(json['disposed_on'] as String),
      entryDate: json['entry_date'] == null
          ? null
          : DateTime.parse(json['entry_date'] as String),
      proceeds: json['proceeds'] as String?,
      proceedsAccountId: json['proceeds_account_id'] as String?,
      version: (json['version'] as num?)?.toInt(),
    );

Map<String, dynamic> _$DisposeAssetInputToJson(DisposeAssetInput instance) =>
    <String, dynamic>{
      'disposed_on': instance.disposedOn.toIso8601String(),
      'entry_date': ?instance.entryDate?.toIso8601String(),
      'proceeds': ?instance.proceeds,
      'proceeds_account_id': ?instance.proceedsAccountId,
      'version': ?instance.version,
    };
