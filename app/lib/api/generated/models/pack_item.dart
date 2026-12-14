// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'pack_item_kind.dart';
import 'pack_outcome.dart';

part 'pack_item.g.dart';

/// What the load did, or would do, with one item of the pack.
@JsonSerializable()
class PackItem {
  const PackItem({
    required this.key,
    required this.kind,
    required this.outcome,
    this.message,
  });
  
  factory PackItem.fromJson(Map<String, Object?> json) => _$PackItemFromJson(json);
  
  /// The natural key: the code of a family, zone, baseline type or model, the key of an.
  /// attribute, the name of a match rule or document template, the zone of its markups,.
  /// `entity/name` of a mapping.
  final String key;
  final PackItemKind kind;

  /// Why the item was refused; only with the outcome `error`.
  @JsonKey(includeIfNull: false)
  final String? message;
  final PackOutcome outcome;

  Map<String, Object?> toJson() => _$PackItemToJson(this);
}
