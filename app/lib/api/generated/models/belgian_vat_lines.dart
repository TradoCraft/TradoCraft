// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'belgian_vat_line.dart';

part 'belgian_vat_lines.g.dart';

@JsonSerializable()
class BelgianVatLines {
  const BelgianVatLines({
    required this.lines,
    required this.truncated,
  });
  
  factory BelgianVatLines.fromJson(Map<String, Object?> json) => _$BelgianVatLinesFromJson(json);
  
  final List<BelgianVatLine> lines;

  /// True when there were more entries than the 5000 returned.
  final bool truncated;

  Map<String, Object?> toJson() => _$BelgianVatLinesToJson(this);
}
