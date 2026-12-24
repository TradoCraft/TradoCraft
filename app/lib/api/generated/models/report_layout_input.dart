// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'layout_line.dart';

part 'report_layout_input.g.dart';

@JsonSerializable()
class ReportLayoutInput {
  const ReportLayoutInput({
    required this.kind,
    required this.lines,
    required this.name,
    this.isDefault,
    this.version,
  });
  
  factory ReportLayoutInput.fromJson(Map<String, Object?> json) => _$ReportLayoutInputFromJson(json);
  
  /// Makes it the default of its kind; the one before is no longer.
  @JsonKey(includeIfNull: false,name: 'is_default')
  final bool? isDefault;

  /// profit_loss | balance_sheet. Ignored by `PUT`: the kind is fixed.
  final String kind;
  final List<LayoutLine> lines;
  final String name;

  /// The version that was read, for `PUT`.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$ReportLayoutInputToJson(this);
}
