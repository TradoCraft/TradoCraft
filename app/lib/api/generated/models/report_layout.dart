// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'layout_line.dart';

part 'report_layout.g.dart';

@JsonSerializable()
class ReportLayout {
  const ReportLayout({
    required this.isDefault,
    required this.kind,
    required this.lines,
    required this.name,
    required this.version,
    this.id,
  });
  
  factory ReportLayout.fromJson(Map<String, Object?> json) => _$ReportLayoutFromJson(json);
  
  /// None for a generic layout, which cannot be changed; copy it to a new one.
  @JsonKey(includeIfNull: false)
  final String? id;

  /// Used when a report names no layout.
  @JsonKey(name: 'is_default')
  final bool isDefault;

  /// profit_loss | balance_sheet
  final String kind;
  final List<LayoutLine> lines;
  final String name;
  final int version;

  Map<String, Object?> toJson() => _$ReportLayoutToJson(this);
}
