// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'resource_kind.dart';

part 'event_resource.g.dart';

/// A resource a meeting books.
@JsonSerializable()
class EventResource {
  const EventResource({
    required this.id,
    required this.kind,
    required this.name,
  });
  
  factory EventResource.fromJson(Map<String, Object?> json) => _$EventResourceFromJson(json);
  
  final String id;
  final ResourceKind kind;
  final String name;

  Map<String, Object?> toJson() => _$EventResourceToJson(this);
}
