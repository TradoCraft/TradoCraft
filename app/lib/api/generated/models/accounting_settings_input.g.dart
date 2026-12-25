// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'accounting_settings_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccountingSettingsInput _$AccountingSettingsInputFromJson(
  Map<String, dynamic> json,
) => AccountingSettingsInput(
  automaticDepreciation: json['automatic_depreciation'] as bool?,
  automaticPosting: json['automatic_posting'] as bool?,
  lockDate: json['lock_date'] == null
      ? null
      : DateTime.parse(json['lock_date'] as String),
  mode: json['mode'] as String?,
);

Map<String, dynamic> _$AccountingSettingsInputToJson(
  AccountingSettingsInput instance,
) => <String, dynamic>{
  'automatic_depreciation': ?instance.automaticDepreciation,
  'automatic_posting': ?instance.automaticPosting,
  'lock_date': ?instance.lockDate?.toIso8601String(),
  'mode': ?instance.mode,
};
