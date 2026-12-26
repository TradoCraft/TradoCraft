// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'backfill_blocked.g.dart';

/// A document the backfill cannot post, which is booked by hand.
@JsonSerializable()
class BackfillBlocked {
  const BackfillBlocked({
    required this.blockedBy,
    required this.id,
    required this.label,
    required this.sourceType,
  });
  
  factory BackfillBlocked.fromJson(Map<String, Object?> json) => _$BackfillBlockedFromJson(json);
  
  /// The number of the document whose entry is missing: an accountant reversed it, or it is on.
  /// another account.
  @JsonKey(name: 'blocked_by')
  final String blockedBy;

  /// The document itself: of a landed cost, its id.
  final String id;

  /// The document, such as the description of the landed cost.
  final String label;

  /// The source its entry would have, such as `landed_cost`.
  @JsonKey(name: 'source_type')
  final String sourceType;

  Map<String, Object?> toJson() => _$BackfillBlockedToJson(this);
}
