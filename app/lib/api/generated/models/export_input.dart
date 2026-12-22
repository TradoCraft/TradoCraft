// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'export_input.g.dart';

/// A new export.
@JsonSerializable()
class ExportInput {
  const ExportInput({
    required this.format,
    this.from,
    this.journalIds,
    this.to,
  });
  
  factory ExportInput.fromJson(Map<String, Object?> json) => _$ExportInputFromJson(json);
  
  /// Only entries dated on or after this day.
  @JsonKey(includeIfNull: false)
  final DateTime? from;

  /// Only entries of these journals (none: every journal).
  @JsonKey(includeIfNull: false,name: 'journal_ids')
  final List<String>? journalIds;

  /// Only entries dated on or before this day.
  @JsonKey(includeIfNull: false)
  final DateTime? to;

  /// csv | xml
  final String format;

  Map<String, Object?> toJson() => _$ExportInputToJson(this);
}
