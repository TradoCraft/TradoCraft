// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'resource_kind.dart';

part 'resource_input.g.dart';

@JsonSerializable()
class ResourceInput {
  const ResourceInput({
    required this.name,
    this.capacity,
    this.description,
    this.kind,
  });
  
  factory ResourceInput.fromJson(Map<String, Object?> json) => _$ResourceInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final int? capacity;
  @JsonKey(includeIfNull: false)
  final String? description;

  /// Defaults to room.
  @JsonKey(includeIfNull: false)
  final ResourceKind? kind;
  final String name;

  Map<String, Object?> toJson() => _$ResourceInputToJson(this);
}
