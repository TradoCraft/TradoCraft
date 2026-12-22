// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'ledger_export.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LedgerExport _$LedgerExportFromJson(Map<String, dynamic> json) => LedgerExport(
  createdAt: DateTime.parse(json['created_at'] as String),
  createdByName: json['created_by_name'] as String,
  entries: (json['entries'] as num).toInt(),
  filename: json['filename'] as String,
  format: json['format'] as String,
  id: json['id'] as String,
  journalIds: (json['journal_ids'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
  lines: (json['lines'] as num).toInt(),
  number: (json['number'] as num).toInt(),
  total: json['total'] as String,
  dateFrom: json['date_from'] == null
      ? null
      : DateTime.parse(json['date_from'] as String),
  dateTo: json['date_to'] == null
      ? null
      : DateTime.parse(json['date_to'] as String),
);

Map<String, dynamic> _$LedgerExportToJson(LedgerExport instance) =>
    <String, dynamic>{
      'created_at': instance.createdAt.toIso8601String(),
      'created_by_name': instance.createdByName,
      'date_from': ?instance.dateFrom?.toIso8601String(),
      'date_to': ?instance.dateTo?.toIso8601String(),
      'entries': instance.entries,
      'filename': instance.filename,
      'format': instance.format,
      'id': instance.id,
      'journal_ids': instance.journalIds,
      'lines': instance.lines,
      'number': instance.number,
      'total': instance.total,
    };
