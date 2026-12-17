// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'choice_option.dart';
import 'custom_field_entity.dart';
import 'custom_field_kind.dart';

part 'custom_field_definition_input.g.dart';

@JsonSerializable()
class CustomFieldDefinitionInput {
  const CustomFieldDefinitionInput({
    required this.entity,
    required this.key,
    required this.kind,
    required this.labels,
    this.active,
    this.options,
    this.sortOrder,
  });
  
  factory CustomFieldDefinitionInput.fromJson(Map<String, Object?> json) => _$CustomFieldDefinitionInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;
  final CustomFieldEntity entity;

  /// snake_case: a lowercase letter first, then lowercase letters, digits and `_`; at most 64.
  /// characters. The import and export column is `cf_<key>`.
  final String key;
  final CustomFieldKind kind;

  /// At least one label, by ISO 639-1 language code.
  final Map<String, String> labels;

  /// At least one for `choice`, forbidden for the other kinds.
  @JsonKey(includeIfNull: false)
  final List<ChoiceOption>? options;
  @JsonKey(includeIfNull: false,name: 'sort_order')
  final int? sortOrder;

  Map<String, Object?> toJson() => _$CustomFieldDefinitionInputToJson(this);
}
