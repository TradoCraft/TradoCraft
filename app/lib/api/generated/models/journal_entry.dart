// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'journal_line.dart';

part 'journal_entry.g.dart';

@JsonSerializable()
class JournalEntry {
  const JournalEntry({
    required this.createdAt,
    required this.createdBy,
    required this.entryDate,
    required this.id,
    required this.journalCode,
    required this.journalId,
    required this.lines,
    required this.memo,
    required this.purpose,
    required this.reference,
    required this.status,
    required this.totalCredit,
    required this.totalDebit,
    required this.updatedAt,
    required this.version,
    this.number,
    this.periodId,
    this.postedAt,
    this.postedBy,
    this.reversedBy,
    this.reversedOf,
    this.sourceId,
    this.sourceType,
  });
  
  factory JournalEntry.fromJson(Map<String, Object?> json) => _$JournalEntryFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'created_by')
  final String createdBy;
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  final String id;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  @JsonKey(name: 'journal_id')
  final String journalId;
  final List<JournalLine> lines;
  final String memo;

  /// Given when the entry is posted: JOURNAL/YEAR/NNNNN.
  @JsonKey(includeIfNull: false)
  final String? number;
  @JsonKey(includeIfNull: false,name: 'period_id')
  final String? periodId;
  @JsonKey(includeIfNull: false,name: 'posted_at')
  final DateTime? postedAt;
  @JsonKey(includeIfNull: false,name: 'posted_by')
  final String? postedBy;
  final String purpose;
  final String reference;

  /// The entry that reverses this one.
  @JsonKey(includeIfNull: false,name: 'reversed_by')
  final String? reversedBy;

  /// The entry this one reverses.
  @JsonKey(includeIfNull: false,name: 'reversed_of')
  final String? reversedOf;
  @JsonKey(includeIfNull: false,name: 'source_id')
  final String? sourceId;
  @JsonKey(includeIfNull: false,name: 'source_type')
  final String? sourceType;

  /// draft | posted
  final String status;
  @JsonKey(name: 'total_credit')
  final String totalCredit;
  @JsonKey(name: 'total_debit')
  final String totalDebit;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;
  final int version;

  Map<String, Object?> toJson() => _$JournalEntryToJson(this);
}
