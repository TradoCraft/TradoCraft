// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'journal_entry_summary.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

JournalEntrySummary _$JournalEntrySummaryFromJson(Map<String, dynamic> json) =>
    JournalEntrySummary(
      entryDate: DateTime.parse(json['entry_date'] as String),
      id: json['id'] as String,
      journalCode: json['journal_code'] as String,
      journalId: json['journal_id'] as String,
      memo: json['memo'] as String,
      reference: json['reference'] as String,
      status: json['status'] as String,
      totalCredit: json['total_credit'] as String,
      totalDebit: json['total_debit'] as String,
      version: (json['version'] as num).toInt(),
      number: json['number'] as String?,
      reversedOf: json['reversed_of'] as String?,
      sourceId: json['source_id'] as String?,
      sourceType: json['source_type'] as String?,
    );

Map<String, dynamic> _$JournalEntrySummaryToJson(
  JournalEntrySummary instance,
) => <String, dynamic>{
  'entry_date': instance.entryDate.toIso8601String(),
  'id': instance.id,
  'journal_code': instance.journalCode,
  'journal_id': instance.journalId,
  'memo': instance.memo,
  'number': ?instance.number,
  'reference': instance.reference,
  'reversed_of': ?instance.reversedOf,
  'source_id': ?instance.sourceId,
  'source_type': ?instance.sourceType,
  'status': instance.status,
  'total_credit': instance.totalCredit,
  'total_debit': instance.totalDebit,
  'version': instance.version,
};
