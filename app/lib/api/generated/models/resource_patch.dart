// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'resource_kind.dart';

part 'resource_patch.g.dart';

/// What to change. Absent fields stay as they are.
@JsonSerializable()
class ResourcePatch {
  const ResourcePatch({
    this.active,
    this.capacity,
    this.clearCapacity,
    this.description,
    this.kind,
    this.name,
  });
  
  factory ResourcePatch.fromJson(Map<String, Object?> json) => _$ResourcePatchFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;
  @JsonKey(includeIfNull: false)
  final int? capacity;

  /// Removes the capacity.
  @JsonKey(includeIfNull: false,name: 'clear_capacity')
  final bool? clearCapacity;
  @JsonKey(includeIfNull: false)
  final String? description;
  @JsonKey(includeIfNull: false)
  final ResourceKind? kind;
  @JsonKey(includeIfNull: false)
  final String? name;

  Map<String, Object?> toJson() => _$ResourcePatchToJson(this);
}
