// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'backfill_input.g.dart';

/// What to backfill.
@JsonSerializable()
class BackfillInput {
  const BackfillInput({
    this.dryRun,
  });
  
  factory BackfillInput.fromJson(Map<String, Object?> json) => _$BackfillInputFromJson(json);
  
  /// Post everything and roll it back, to see what would be posted and whether anything blocks.
  @JsonKey(includeIfNull: false,name: 'dry_run')
  final bool? dryRun;

  Map<String, Object?> toJson() => _$BackfillInputToJson(this);
}
