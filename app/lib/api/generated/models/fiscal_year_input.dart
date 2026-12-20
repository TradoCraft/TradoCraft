// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'fiscal_year_input.g.dart';

@JsonSerializable()
class FiscalYearInput {
  const FiscalYearInput({
    required this.startDate,
    this.endDate,
    this.name,
  });
  
  factory FiscalYearInput.fromJson(Map<String, Object?> json) => _$FiscalYearInputFromJson(json);
  
  /// Default: one year after the start, less a day.
  @JsonKey(includeIfNull: false,name: 'end_date')
  final DateTime? endDate;

  /// Default: the year, or both years when it spans two (2027-2028).
  @JsonKey(includeIfNull: false)
  final String? name;
  @JsonKey(name: 'start_date')
  final DateTime startDate;

  Map<String, Object?> toJson() => _$FiscalYearInputToJson(this);
}
