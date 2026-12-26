// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'fiscal_period.dart';

part 'fiscal_year.g.dart';

@JsonSerializable()
class FiscalYear {
  const FiscalYear({
    required this.endDate,
    required this.id,
    required this.name,
    required this.periods,
    required this.startDate,
    this.closedAt,
    this.closingEntryId,
    this.closingEntryNumber,
    this.result,
  });
  
  factory FiscalYear.fromJson(Map<String, Object?> json) => _$FiscalYearFromJson(json);
  
  /// When the year was closed; empty while it is not.
  @JsonKey(includeIfNull: false,name: 'closed_at')
  final DateTime? closedAt;

  /// The entry that took the result to equity. A closed year without any income or expense has.
  /// none.
  @JsonKey(includeIfNull: false,name: 'closing_entry_id')
  final String? closingEntryId;
  @JsonKey(includeIfNull: false,name: 'closing_entry_number')
  final String? closingEntryNumber;
  @JsonKey(name: 'end_date')
  final DateTime endDate;
  final String id;
  final String name;
  final List<FiscalPeriod> periods;

  /// The profit (positive) or loss of a closed year.
  @JsonKey(includeIfNull: false)
  final String? result;
  @JsonKey(name: 'start_date')
  final DateTime startDate;

  Map<String, Object?> toJson() => _$FiscalYearToJson(this);
}
