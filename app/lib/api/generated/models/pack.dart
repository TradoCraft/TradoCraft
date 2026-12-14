// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'attribute_definition_input.dart';
import 'baseline_item_type_input.dart';
import 'match_rule_input.dart';
import 'model_export.dart';
import 'pack_document_template.dart';
import 'pack_info.dart';
import 'pack_mapping.dart';
import 'pack_zone_markups.dart';
import 'price_zone_input.dart';
import 'product_family_input.dart';

part 'pack.g.dart';

/// An integrator's pack. Sections are loaded in this order: product families, price zones,.
/// baseline item types, attribute definitions, match rules, zone markups, import mappings,.
/// configurators, document templates.
@JsonSerializable()
class Pack {
  const Pack({
    required this.format,
    required this.formatVersion,
    required this.pack,
    this.attributeDefinitions,
    this.baselineItemTypes,
    this.configurators,
    this.documentTemplates,
    this.importMappings,
    this.matchRules,
    this.priceZones,
    this.productFamilies,
    this.zoneMarkups,
  });
  
  factory Pack.fromJson(Map<String, Object?> json) => _$PackFromJson(json);
  
  /// Found again by `key`.
  @JsonKey(includeIfNull: false,name: 'attribute_definitions')
  final List<AttributeDefinitionInput>? attributeDefinitions;

  /// Site baseline item types (ADR 0068), found again by `code`. A type may name another type.
  /// of the same pack as a parent, whatever their order.
  @JsonKey(includeIfNull: false,name: 'baseline_item_types')
  final List<BaselineItemTypeInput>? baselineItemTypes;

  /// Configurator exports (`tradocraft.configurator`), found again by the code of the model.
  /// Each is installed as the active revision.
  @JsonKey(includeIfNull: false)
  final List<ModelExport>? configurators;

  /// The company's own document templates, found again by `name`.
  @JsonKey(includeIfNull: false,name: 'document_templates')
  final List<PackDocumentTemplate>? documentTemplates;

  /// Always `tradocraft.pack`.
  final String format;
  @JsonKey(name: 'format_version')
  final int formatVersion;

  /// Found again by `entity` and `name`.
  @JsonKey(includeIfNull: false,name: 'import_mappings')
  final List<PackMapping>? importMappings;

  /// Match rules (ADR 0068), found again by `name`.
  @JsonKey(includeIfNull: false,name: 'match_rules')
  final List<MatchRuleInput>? matchRules;
  final PackInfo pack;

  /// Found again by `code`.
  @JsonKey(includeIfNull: false,name: 'price_zones')
  final List<PriceZoneInput>? priceZones;

  /// Found again by `code`.
  @JsonKey(includeIfNull: false,name: 'product_families')
  final List<ProductFamilyInput>? productFamilies;

  /// Found again by `zone`.
  @JsonKey(includeIfNull: false,name: 'zone_markups')
  final List<PackZoneMarkups>? zoneMarkups;

  Map<String, Object?> toJson() => _$PackToJson(this);
}
