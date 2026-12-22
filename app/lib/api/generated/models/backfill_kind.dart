// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'backfill_kind.g.dart';

/// The documents of one kind the backfill looked at.
@JsonSerializable()
class BackfillKind {
  const BackfillKind({
    required this.documents,
    required this.entries,
    required this.sourceType,
  });
  
  factory BackfillKind.fromJson(Map<String, Object?> json) => _$BackfillKindFromJson(json);
  
  /// Documents that had no entry.
  final int documents;

  /// Entries written for them (a document worth nothing writes none).
  final int entries;

  /// The source of their entries, such as `customer_invoice` or `stock_move`.
  @JsonKey(name: 'source_type')
  final String sourceType;

  Map<String, Object?> toJson() => _$BackfillKindToJson(this);
}
