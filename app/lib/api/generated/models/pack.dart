// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'attribute_definition_input.dart';
import 'model_export.dart';
import 'pack_info.dart';
import 'pack_mapping.dart';
import 'product_family_input.dart';

part 'pack.g.dart';

/// An integrator's pack. Sections are loaded in this order: product families, attribute.
/// definitions, import mappings, configurators.
@JsonSerializable()
class Pack {
  const Pack({
    required this.format,
    required this.formatVersion,
    required this.pack,
    this.attributeDefinitions,
    this.configurators,
    this.importMappings,
    this.productFamilies,
  });
  
  factory Pack.fromJson(Map<String, Object?> json) => _$PackFromJson(json);
  
  /// Found again by `key`.
  @JsonKey(includeIfNull: false,name: 'attribute_definitions')
  final List<AttributeDefinitionInput>? attributeDefinitions;

  /// Configurator exports (`tradocraft.configurator`), found again by the code of the model.
  /// Each is installed as the active revision.
  @JsonKey(includeIfNull: false)
  final List<ModelExport>? configurators;

  /// Always `tradocraft.pack`.
  final String format;
  @JsonKey(name: 'format_version')
  final int formatVersion;

  /// Found again by `entity` and `name`.
  @JsonKey(includeIfNull: false,name: 'import_mappings')
  final List<PackMapping>? importMappings;
  final PackInfo pack;

  /// Found again by `code`.
  @JsonKey(includeIfNull: false,name: 'product_families')
  final List<ProductFamilyInput>? productFamilies;

  Map<String, Object?> toJson() => _$PackToJson(this);
}
