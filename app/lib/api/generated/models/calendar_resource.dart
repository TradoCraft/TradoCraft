// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'resource_kind.dart';

part 'calendar_resource.g.dart';

/// A room or another thing that can be booked with a meeting.
@JsonSerializable()
class CalendarResource {
  const CalendarResource({
    required this.active,
    required this.description,
    required this.id,
    required this.kind,
    required this.name,
    this.capacity,
  });
  
  factory CalendarResource.fromJson(Map<String, Object?> json) => _$CalendarResourceFromJson(json);
  
  /// An inactive resource keeps its bookings but cannot be booked again.
  final bool active;

  /// How many people a room seats.
  @JsonKey(includeIfNull: false)
  final int? capacity;
  final String description;
  final String id;
  final ResourceKind kind;
  final String name;

  Map<String, Object?> toJson() => _$CalendarResourceToJson(this);
}
