// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'activate_asset_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ActivateAssetInput _$ActivateAssetInputFromJson(Map<String, dynamic> json) =>
    ActivateAssetInput(
      entryDate: json['entry_date'] == null
          ? null
          : DateTime.parse(json['entry_date'] as String),
      version: (json['version'] as num?)?.toInt(),
    );

Map<String, dynamic> _$ActivateAssetInputToJson(ActivateAssetInput instance) =>
    <String, dynamic>{
      'entry_date': ?instance.entryDate?.toIso8601String(),
      'version': ?instance.version,
    };
