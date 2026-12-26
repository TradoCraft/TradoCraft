// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'backfill_blocked.dart';
import 'backfill_kind.dart';

part 'backfill_report.g.dart';

/// What the backfill posted, or would post in a dry run.
@JsonSerializable()
class BackfillReport {
  const BackfillReport({
    required this.blocked,
    required this.dryRun,
    required this.entries,
    required this.kinds,
  });
  
  factory BackfillReport.fromJson(Map<String, Object?> json) => _$BackfillReportFromJson(json);
  
  /// What was left out and has to be booked by hand.
  final List<BackfillBlocked> blocked;
  @JsonKey(name: 'dry_run')
  final bool dryRun;

  /// All entries written.
  final int entries;

  /// Per kind of document, in the order they were posted; kinds without documents are left out.
  final List<BackfillKind> kinds;

  Map<String, Object?> toJson() => _$BackfillReportToJson(this);
}
