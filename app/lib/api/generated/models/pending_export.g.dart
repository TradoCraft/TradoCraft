// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pending_export.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PendingExport _$PendingExportFromJson(Map<String, dynamic> json) =>
    PendingExport(
      entries: (json['entries'] as num).toInt(),
      lines: (json['lines'] as num).toInt(),
      total: json['total'] as String,
      firstDate: json['first_date'] == null
          ? null
          : DateTime.parse(json['first_date'] as String),
      lastDate: json['last_date'] == null
          ? null
          : DateTime.parse(json['last_date'] as String),
    );

Map<String, dynamic> _$PendingExportToJson(PendingExport instance) =>
    <String, dynamic>{
      'entries': instance.entries,
      'first_date': ?instance.firstDate?.toIso8601String(),
      'last_date': ?instance.lastDate?.toIso8601String(),
      'lines': instance.lines,
      'total': instance.total,
    };
