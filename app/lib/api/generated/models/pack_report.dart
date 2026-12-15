// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'pack_info.dart';
import 'pack_item.dart';

part 'pack_report.g.dart';

/// The result of a load or of a dry run.
@JsonSerializable()
class PackReport {
  const PackReport({
    required this.applied,
    required this.created,
    required this.dryRun,
    required this.errors,
    required this.items,
    required this.pack,
    required this.unchanged,
    required this.updated,
  });
  
  factory PackReport.fromJson(Map<String, Object?> json) => _$PackReportFromJson(json);
  
  /// Whether the changes were stored: false for a dry run.
  final bool applied;
  final int created;
  @JsonKey(name: 'dry_run')
  final bool dryRun;
  final int errors;
  final List<PackItem> items;
  final PackInfo pack;
  final int unchanged;
  final int updated;

  Map<String, Object?> toJson() => _$PackReportToJson(this);
}
