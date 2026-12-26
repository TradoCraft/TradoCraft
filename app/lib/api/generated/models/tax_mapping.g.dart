// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'tax_mapping.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

TaxMapping _$TaxMappingFromJson(Map<String, dynamic> json) => TaxMapping(
  baseTags: (json['base_tags'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
  direction: json['direction'] as String,
  dueTags: (json['due_tags'] as List<dynamic>).map((e) => e as String).toList(),
  id: json['id'] as String,
  taxCode: json['tax_code'] as String,
  taxTags: (json['tax_tags'] as List<dynamic>).map((e) => e as String).toList(),
  vatRate: json['vat_rate'] as String,
  vatRegime: json['vat_regime'] as String,
  version: (json['version'] as num).toInt(),
  accountId: json['account_id'] as String?,
  dueAccountId: json['due_account_id'] as String?,
);

Map<String, dynamic> _$TaxMappingToJson(TaxMapping instance) =>
    <String, dynamic>{
      'account_id': ?instance.accountId,
      'base_tags': instance.baseTags,
      'direction': instance.direction,
      'due_account_id': ?instance.dueAccountId,
      'due_tags': instance.dueTags,
      'id': instance.id,
      'tax_code': instance.taxCode,
      'tax_tags': instance.taxTags,
      'vat_rate': instance.vatRate,
      'vat_regime': instance.vatRegime,
      'version': instance.version,
    };
