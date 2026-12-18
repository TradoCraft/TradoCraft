// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'external_source.g.dart';

/// A source label in use for an entity, with the number of references stored under it.
@JsonSerializable()
class ExternalSource {
  const ExternalSource({
    required this.count,
    required this.source,
  });
  
  factory ExternalSource.fromJson(Map<String, Object?> json) => _$ExternalSourceFromJson(json);
  
  /// How many references of the entity carry this label.
  final int count;

  /// The label of the other system.
  final String source;

  Map<String, Object?> toJson() => _$ExternalSourceToJson(this);
}
