// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'update_einvoice_settings_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

UpdateEinvoiceSettingsInput _$UpdateEinvoiceSettingsInputFromJson(
  Map<String, dynamic> json,
) => UpdateEinvoiceSettingsInput(
  iban: json['iban'] as String?,
  peppolId: json['peppol_id'] as String?,
  requiredToPost: json['required_to_post'] as bool?,
  zeroVatCategory: json['zero_vat_category'] as String?,
  zeroVatReason: json['zero_vat_reason'] as String?,
);

Map<String, dynamic> _$UpdateEinvoiceSettingsInputToJson(
  UpdateEinvoiceSettingsInput instance,
) => <String, dynamic>{
  'iban': instance.iban,
  'peppol_id': instance.peppolId,
  'required_to_post': instance.requiredToPost,
  'zero_vat_category': instance.zeroVatCategory,
  'zero_vat_reason': instance.zeroVatReason,
};
