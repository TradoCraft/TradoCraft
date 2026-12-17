// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'custom_field_entity.dart';
import 'custom_field_kind.dart';
import 'profile_option.dart';

part 'profile_custom_field.g.dart';

/// A custom-field definition in a profile: the body that creates a definition.
/// (`CustomFieldDefinitionInput`), with unknown keys refused.
@JsonSerializable()
class ProfileCustomField {
  const ProfileCustomField({
    required this.entity,
    required this.key,
    required this.kind,
    required this.labels,
    this.active,
    this.options,
    this.sortOrder,
  });
  
  factory ProfileCustomField.fromJson(Map<String, Object?> json) => _$ProfileCustomFieldFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;
  final CustomFieldEntity entity;
  final String key;
  final CustomFieldKind kind;
  final Map<String, String> labels;
  @JsonKey(includeIfNull: false)
  final List<ProfileOption>? options;
  @JsonKey(includeIfNull: false,name: 'sort_order')
  final int? sortOrder;

  Map<String, Object?> toJson() => _$ProfileCustomFieldToJson(this);
}
