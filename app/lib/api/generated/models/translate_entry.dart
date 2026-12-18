// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'translate_entry.g.dart';

/// One entry of a translation.
@JsonSerializable()
class TranslateEntry {
  const TranslateEntry({
    required this.from,
    required this.to,
  });
  
  factory TranslateEntry.fromJson(Map<String, Object?> json) => _$TranslateEntryFromJson(json);
  
  /// The cell to match, compared trimmed and without regard to case; empty matches an empty.
  /// cell.
  final String from;

  /// What the cell becomes, exactly as written (empty makes the cell empty).
  final String to;

  Map<String, Object?> toJson() => _$TranslateEntryToJson(this);
}
