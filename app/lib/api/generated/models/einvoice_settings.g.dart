// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_settings.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceSettings _$EinvoiceSettingsFromJson(Map<String, dynamic> json) =>
    EinvoiceSettings(
      peppolId: json['peppol_id'] as String,
      requiredToPost: json['required_to_post'] as bool,
      zeroVatReason: json['zero_vat_reason'] as String,
      effectivePeppolId: json['effective_peppol_id'] as String?,
      iban: json['iban'] as String?,
      updatedAt: json['updated_at'] == null
          ? null
          : DateTime.parse(json['updated_at'] as String),
      zeroVatCategory: json['zero_vat_category'] as String?,
    );

Map<String, dynamic> _$EinvoiceSettingsToJson(EinvoiceSettings instance) =>
    <String, dynamic>{
      'effective_peppol_id': ?instance.effectivePeppolId,
      'iban': ?instance.iban,
      'peppol_id': instance.peppolId,
      'required_to_post': instance.requiredToPost,
      'updated_at': ?instance.updatedAt?.toIso8601String(),
      'zero_vat_category': ?instance.zeroVatCategory,
      'zero_vat_reason': instance.zeroVatReason,
    };
