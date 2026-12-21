// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'line_input.dart';

part 'journal_entry_input.g.dart';

@JsonSerializable()
class JournalEntryInput {
  const JournalEntryInput({
    required this.entryDate,
    required this.journalId,
    required this.lines,
    this.memo,
    this.reference,
    this.version,
  });
  
  factory JournalEntryInput.fromJson(Map<String, Object?> json) => _$JournalEntryInputFromJson(json);
  
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'journal_id')
  final String journalId;
  final List<LineInput> lines;
  @JsonKey(includeIfNull: false)
  final String? memo;
  @JsonKey(includeIfNull: false)
  final String? reference;

  /// The version that was read, for `PUT`.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$JournalEntryInputToJson(this);
}
