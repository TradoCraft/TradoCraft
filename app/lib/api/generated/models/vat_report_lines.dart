// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'vat_report_line.dart';

part 'vat_report_lines.g.dart';

@JsonSerializable()
class VatReportLines {
  const VatReportLines({
    required this.lines,
    required this.truncated,
  });
  
  factory VatReportLines.fromJson(Map<String, Object?> json) => _$VatReportLinesFromJson(json);
  
  final List<VatReportLine> lines;

  /// True when there were more lines than the 5000 returned.
  final bool truncated;

  Map<String, Object?> toJson() => _$VatReportLinesToJson(this);
}
