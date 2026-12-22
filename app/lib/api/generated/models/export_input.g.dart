// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'export_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ExportInput _$ExportInputFromJson(Map<String, dynamic> json) => ExportInput(
  format: json['format'] as String,
  from: json['from'] == null ? null : DateTime.parse(json['from'] as String),
  journalIds: (json['journal_ids'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  to: json['to'] == null ? null : DateTime.parse(json['to'] as String),
);

Map<String, dynamic> _$ExportInputToJson(ExportInput instance) =>
    <String, dynamic>{
      'from': ?instance.from?.toIso8601String(),
      'journal_ids': ?instance.journalIds,
      'to': ?instance.to?.toIso8601String(),
      'format': instance.format,
    };
