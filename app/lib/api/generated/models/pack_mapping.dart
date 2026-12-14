// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'column_pair.dart';
import 'match_on.dart';
import 'on_duplicate.dart';
import 'row_filter.dart';

part 'pack_mapping.g.dart';

/// A saved column mapping in a pack. Unlike the endpoint that saves one mapping, a pack states.
/// the whole mapping: what is left out gets its default, not the stored value.
@JsonSerializable()
class PackMapping {
  const PackMapping({
    required this.columns,
    required this.entity,
    required this.name,
    this.filters,
    this.matchOn,
    this.onDuplicate,
  });
  
  factory PackMapping.fromJson(Map<String, Object?> json) => _$PackMappingFromJson(json);
  
  final List<ColumnPair> columns;
  final String entity;
  @JsonKey(includeIfNull: false)
  final List<RowFilter>? filters;

  /// `key` when absent.
  @JsonKey(includeIfNull: false,name: 'match_on')
  final MatchOn? matchOn;
  final String name;
  @JsonKey(includeIfNull: false,name: 'on_duplicate')
  final OnDuplicate? onDuplicate;

  Map<String, Object?> toJson() => _$PackMappingToJson(this);
}
