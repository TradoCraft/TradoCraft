// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'export_filter.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ExportFilter _$ExportFilterFromJson(Map<String, dynamic> json) => ExportFilter(
  from: json['from'] == null ? null : DateTime.parse(json['from'] as String),
  journalIds: (json['journal_ids'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  to: json['to'] == null ? null : DateTime.parse(json['to'] as String),
);

Map<String, dynamic> _$ExportFilterToJson(ExportFilter instance) =>
    <String, dynamic>{
      'from': ?instance.from?.toIso8601String(),
      'journal_ids': ?instance.journalIds,
      'to': ?instance.to?.toIso8601String(),
    };
