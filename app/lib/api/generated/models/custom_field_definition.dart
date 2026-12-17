// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'choice_option.dart';
import 'custom_field_entity.dart';
import 'custom_field_kind.dart';

part 'custom_field_definition.g.dart';

@JsonSerializable()
class CustomFieldDefinition {
  const CustomFieldDefinition({
    required this.active,
    required this.entity,
    required this.id,
    required this.key,
    required this.kind,
    required this.labels,
    required this.options,
    required this.sortOrder,
  });
  
  factory CustomFieldDefinition.fromJson(Map<String, Object?> json) => _$CustomFieldDefinitionFromJson(json);
  
  /// A retired definition keeps its stored values readable but accepts no new ones.
  final bool active;
  final CustomFieldEntity entity;
  final String id;
  final String key;
  final CustomFieldKind kind;

  /// What a person sees, by ISO 639-1 language code; at least one.
  final Map<String, String> labels;

  /// The options of a `choice`; empty for the other kinds.
  final List<ChoiceOption> options;
  @JsonKey(name: 'sort_order')
  final int sortOrder;

  Map<String, Object?> toJson() => _$CustomFieldDefinitionToJson(this);
}
