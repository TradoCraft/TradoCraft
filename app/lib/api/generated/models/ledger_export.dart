// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'ledger_export.g.dart';

/// An export that was made.
@JsonSerializable()
class LedgerExport {
  const LedgerExport({
    required this.createdAt,
    required this.createdByName,
    required this.entries,
    required this.filename,
    required this.format,
    required this.id,
    required this.journalIds,
    required this.lines,
    required this.number,
    required this.total,
    this.dateFrom,
    this.dateTo,
  });
  
  factory LedgerExport.fromJson(Map<String, Object?> json) => _$LedgerExportFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'created_by_name')
  final String createdByName;
  @JsonKey(includeIfNull: false,name: 'date_from')
  final DateTime? dateFrom;
  @JsonKey(includeIfNull: false,name: 'date_to')
  final DateTime? dateTo;
  final int entries;

  /// The name the file is downloaded under.
  final String filename;
  final String format;
  final String id;
  @JsonKey(name: 'journal_ids')
  final List<String> journalIds;
  final int lines;
  final int number;
  final String total;

  Map<String, Object?> toJson() => _$LedgerExportToJson(this);
}
