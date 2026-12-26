// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'tax_mapping_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

TaxMappingInput _$TaxMappingInputFromJson(Map<String, dynamic> json) =>
    TaxMappingInput(
      direction: json['direction'] as String,
      vatRate: json['vat_rate'] as String,
      vatRegime: json['vat_regime'] as String,
      accountId: json['account_id'] as String?,
      baseTags: (json['base_tags'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      dueAccountId: json['due_account_id'] as String?,
      dueTags: (json['due_tags'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      taxCode: json['tax_code'] as String?,
      taxTags: (json['tax_tags'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      version: (json['version'] as num?)?.toInt(),
    );

Map<String, dynamic> _$TaxMappingInputToJson(TaxMappingInput instance) =>
    <String, dynamic>{
      'account_id': ?instance.accountId,
      'base_tags': ?instance.baseTags,
      'direction': instance.direction,
      'due_account_id': ?instance.dueAccountId,
      'due_tags': ?instance.dueTags,
      'tax_code': ?instance.taxCode,
      'tax_tags': ?instance.taxTags,
      'vat_rate': instance.vatRate,
      'vat_regime': instance.vatRegime,
      'version': ?instance.version,
    };
