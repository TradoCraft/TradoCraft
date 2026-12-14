// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pack.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Pack _$PackFromJson(Map<String, dynamic> json) => Pack(
  format: json['format'] as String,
  formatVersion: (json['format_version'] as num).toInt(),
  pack: PackInfo.fromJson(json['pack'] as Map<String, dynamic>),
  attributeDefinitions: (json['attribute_definitions'] as List<dynamic>?)
      ?.map((e) => AttributeDefinitionInput.fromJson(e as Map<String, dynamic>))
      .toList(),
  baselineItemTypes: (json['baseline_item_types'] as List<dynamic>?)
      ?.map((e) => BaselineItemTypeInput.fromJson(e as Map<String, dynamic>))
      .toList(),
  configurators: (json['configurators'] as List<dynamic>?)
      ?.map((e) => ModelExport.fromJson(e as Map<String, dynamic>))
      .toList(),
  documentTemplates: (json['document_templates'] as List<dynamic>?)
      ?.map((e) => PackDocumentTemplate.fromJson(e as Map<String, dynamic>))
      .toList(),
  importMappings: (json['import_mappings'] as List<dynamic>?)
      ?.map((e) => PackMapping.fromJson(e as Map<String, dynamic>))
      .toList(),
  matchRules: (json['match_rules'] as List<dynamic>?)
      ?.map((e) => MatchRuleInput.fromJson(e as Map<String, dynamic>))
      .toList(),
  priceZones: (json['price_zones'] as List<dynamic>?)
      ?.map((e) => PriceZoneInput.fromJson(e as Map<String, dynamic>))
      .toList(),
  productFamilies: (json['product_families'] as List<dynamic>?)
      ?.map((e) => ProductFamilyInput.fromJson(e as Map<String, dynamic>))
      .toList(),
  zoneMarkups: (json['zone_markups'] as List<dynamic>?)
      ?.map((e) => PackZoneMarkups.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$PackToJson(Pack instance) => <String, dynamic>{
  'attribute_definitions': ?instance.attributeDefinitions,
  'baseline_item_types': ?instance.baselineItemTypes,
  'configurators': ?instance.configurators,
  'document_templates': ?instance.documentTemplates,
  'format': instance.format,
  'format_version': instance.formatVersion,
  'import_mappings': ?instance.importMappings,
  'match_rules': ?instance.matchRules,
  'pack': instance.pack,
  'price_zones': ?instance.priceZones,
  'product_families': ?instance.productFamilies,
  'zone_markups': ?instance.zoneMarkups,
};
