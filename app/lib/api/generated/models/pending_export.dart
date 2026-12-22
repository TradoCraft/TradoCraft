// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'pending_export.g.dart';

/// What an export with these filters would take.
@JsonSerializable()
class PendingExport {
  const PendingExport({
    required this.entries,
    required this.lines,
    required this.total,
    this.firstDate,
    this.lastDate,
  });
  
  factory PendingExport.fromJson(Map<String, Object?> json) => _$PendingExportFromJson(json);
  
  final int entries;
  @JsonKey(includeIfNull: false,name: 'first_date')
  final DateTime? firstDate;
  @JsonKey(includeIfNull: false,name: 'last_date')
  final DateTime? lastDate;
  final int lines;

  /// The sum of the debits, in the company currency.
  final String total;

  Map<String, Object?> toJson() => _$PendingExportToJson(this);
}
