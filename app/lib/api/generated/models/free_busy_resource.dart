// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'busy_block.dart';

part 'free_busy_resource.g.dart';

/// When a room or another resource is booked (ADR 0137).
@JsonSerializable()
class FreeBusyResource {
  const FreeBusyResource({
    required this.busy,
    required this.name,
    required this.resourceId,
  });
  
  factory FreeBusyResource.fromJson(Map<String, Object?> json) => _$FreeBusyResourceFromJson(json);
  
  /// Merged: blocks that touch or overlap are one.
  final List<BusyBlock> busy;
  final String name;
  @JsonKey(name: 'resource_id')
  final String resourceId;

  Map<String, Object?> toJson() => _$FreeBusyResourceToJson(this);
}
