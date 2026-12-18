// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'column_pair.dart';
import 'match_on.dart';
import 'on_duplicate.dart';
import 'row_filter.dart';

part 'mapping_input.g.dart';

@JsonSerializable()
class MappingInput {
  const MappingInput({
    required this.columns,
    required this.entity,
    required this.name,
    this.filters,
    this.matchOn,
    this.onDuplicate,
    this.supportsTransforms,
  });
  
  factory MappingInput.fromJson(Map<String, Object?> json) => _$MappingInputFromJson(json);
  
  final List<ColumnPair> columns;
  final String entity;

  /// Conditions that skip a row; absent keeps those of an existing mapping, `[]` removes them.
  @JsonKey(includeIfNull: false)
  final List<RowFilter>? filters;

  /// How runs match rows (ADR 0103); absent keeps it (`key` if new or `external_id` unmapped).
  @JsonKey(includeIfNull: false,name: 'match_on')
  final MatchOn? matchOn;

  /// Saving under an existing name replaces that mapping.
  final String name;

  /// The rule for duplicate keys; absent keeps that of an existing mapping (`error` if new).
  @JsonKey(includeIfNull: false,name: 'on_duplicate')
  final OnDuplicate? onDuplicate;

  /// Set when the editor understands transforms and can intentionally remove them.
  @JsonKey(includeIfNull: false,name: 'supports_transforms')
  final bool? supportsTransforms;

  Map<String, Object?> toJson() => _$MappingInputToJson(this);
}
