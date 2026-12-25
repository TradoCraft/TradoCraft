// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'delivery_settings.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DeliverySettings _$DeliverySettingsFromJson(Map<String, dynamic> json) =>
    DeliverySettings(
      closurePolicy: json['closure_policy'] as String,
      gs1CompanyPrefix: json['gs1_company_prefix'] as String?,
    );

Map<String, dynamic> _$DeliverySettingsToJson(DeliverySettings instance) =>
    <String, dynamic>{
      'closure_policy': instance.closurePolicy,
      'gs1_company_prefix': ?instance.gs1CompanyPrefix,
    };
