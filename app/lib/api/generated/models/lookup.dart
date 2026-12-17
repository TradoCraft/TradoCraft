// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'lookup.g.dart';

/// The cell holds the id another system gave to a record; it becomes that record's key.
@JsonSerializable()
class Lookup {
  const Lookup({
    required this.entity,
    required this.source,
  });
  
  factory Lookup.fromJson(Map<String, Object?> json) => _$LookupFromJson(json);
  
  /// The import entity of the record, e.g. `customers`; it must keep external references.
  final String entity;

  /// The label of the other system the ids belong to (`external_source` of the references).
  final String source;

  Map<String, Object?> toJson() => _$LookupToJson(this);
}
