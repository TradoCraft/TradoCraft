// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'journal_entry_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

JournalEntryInput _$JournalEntryInputFromJson(Map<String, dynamic> json) =>
    JournalEntryInput(
      entryDate: DateTime.parse(json['entry_date'] as String),
      journalId: json['journal_id'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => LineInput.fromJson(e as Map<String, dynamic>))
          .toList(),
      memo: json['memo'] as String?,
      reference: json['reference'] as String?,
      version: (json['version'] as num?)?.toInt(),
    );

Map<String, dynamic> _$JournalEntryInputToJson(JournalEntryInput instance) =>
    <String, dynamic>{
      'entry_date': instance.entryDate.toIso8601String(),
      'journal_id': instance.journalId,
      'lines': instance.lines,
      'memo': ?instance.memo,
      'reference': ?instance.reference,
      'version': ?instance.version,
    };
