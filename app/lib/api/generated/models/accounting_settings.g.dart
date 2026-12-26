// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'accounting_settings.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccountingSettings _$AccountingSettingsFromJson(Map<String, dynamic> json) =>
    AccountingSettings(
      automaticDepreciation: json['automatic_depreciation'] as bool,
      automaticPosting: json['automatic_posting'] as bool,
      countryCode: json['country_code'] as String,
      mode: json['mode'] as String,
      lockDate: json['lock_date'] == null
          ? null
          : DateTime.parse(json['lock_date'] as String),
    );

Map<String, dynamic> _$AccountingSettingsToJson(AccountingSettings instance) =>
    <String, dynamic>{
      'automatic_depreciation': instance.automaticDepreciation,
      'automatic_posting': instance.automaticPosting,
      'country_code': instance.countryCode,
      'lock_date': ?instance.lockDate?.toIso8601String(),
      'mode': instance.mode,
    };
