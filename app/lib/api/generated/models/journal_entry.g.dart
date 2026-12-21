// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'journal_entry.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

JournalEntry _$JournalEntryFromJson(Map<String, dynamic> json) => JournalEntry(
  createdAt: DateTime.parse(json['created_at'] as String),
  createdBy: json['created_by'] as String,
  entryDate: DateTime.parse(json['entry_date'] as String),
  id: json['id'] as String,
  journalCode: json['journal_code'] as String,
  journalId: json['journal_id'] as String,
  lines: (json['lines'] as List<dynamic>)
      .map((e) => JournalLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  memo: json['memo'] as String,
  purpose: json['purpose'] as String,
  reference: json['reference'] as String,
  status: json['status'] as String,
  totalCredit: json['total_credit'] as String,
  totalDebit: json['total_debit'] as String,
  updatedAt: DateTime.parse(json['updated_at'] as String),
  version: (json['version'] as num).toInt(),
  number: json['number'] as String?,
  periodId: json['period_id'] as String?,
  postedAt: json['posted_at'] == null
      ? null
      : DateTime.parse(json['posted_at'] as String),
  postedBy: json['posted_by'] as String?,
  reversedBy: json['reversed_by'] as String?,
  reversedOf: json['reversed_of'] as String?,
  sourceId: json['source_id'] as String?,
  sourceType: json['source_type'] as String?,
);

Map<String, dynamic> _$JournalEntryToJson(JournalEntry instance) =>
    <String, dynamic>{
      'created_at': instance.createdAt.toIso8601String(),
      'created_by': instance.createdBy,
      'entry_date': instance.entryDate.toIso8601String(),
      'id': instance.id,
      'journal_code': instance.journalCode,
      'journal_id': instance.journalId,
      'lines': instance.lines,
      'memo': instance.memo,
      'number': ?instance.number,
      'period_id': ?instance.periodId,
      'posted_at': ?instance.postedAt?.toIso8601String(),
      'posted_by': ?instance.postedBy,
      'purpose': instance.purpose,
      'reference': instance.reference,
      'reversed_by': ?instance.reversedBy,
      'reversed_of': ?instance.reversedOf,
      'source_id': ?instance.sourceId,
      'source_type': ?instance.sourceType,
      'status': instance.status,
      'total_credit': instance.totalCredit,
      'total_debit': instance.totalDebit,
      'updated_at': instance.updatedAt.toIso8601String(),
      'version': instance.version,
    };
