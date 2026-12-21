// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'journal_entry_summary.g.dart';

@JsonSerializable()
class JournalEntrySummary {
  const JournalEntrySummary({
    required this.entryDate,
    required this.id,
    required this.journalCode,
    required this.journalId,
    required this.memo,
    required this.reference,
    required this.status,
    required this.totalCredit,
    required this.totalDebit,
    required this.version,
    this.number,
    this.reversedOf,
    this.sourceId,
    this.sourceType,
  });
  
  factory JournalEntrySummary.fromJson(Map<String, Object?> json) => _$JournalEntrySummaryFromJson(json);
  
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  final String id;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  @JsonKey(name: 'journal_id')
  final String journalId;
  final String memo;
  @JsonKey(includeIfNull: false)
  final String? number;
  final String reference;
  @JsonKey(includeIfNull: false,name: 'reversed_of')
  final String? reversedOf;
  @JsonKey(includeIfNull: false,name: 'source_id')
  final String? sourceId;
  @JsonKey(includeIfNull: false,name: 'source_type')
  final String? sourceType;
  final String status;
  @JsonKey(name: 'total_credit')
  final String totalCredit;
  @JsonKey(name: 'total_debit')
  final String totalDebit;
  final int version;

  Map<String, Object?> toJson() => _$JournalEntrySummaryToJson(this);
}
