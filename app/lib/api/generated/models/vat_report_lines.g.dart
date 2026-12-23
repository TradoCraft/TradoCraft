// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'vat_report_lines.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

VatReportLines _$VatReportLinesFromJson(Map<String, dynamic> json) =>
    VatReportLines(
      lines: (json['lines'] as List<dynamic>)
          .map((e) => VatReportLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      truncated: json['truncated'] as bool,
    );

Map<String, dynamic> _$VatReportLinesToJson(VatReportLines instance) =>
    <String, dynamic>{'lines': instance.lines, 'truncated': instance.truncated};
