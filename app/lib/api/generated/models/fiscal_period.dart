// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'fiscal_period.g.dart';

@JsonSerializable()
class FiscalPeriod {
  const FiscalPeriod({
    required this.endDate,
    required this.fiscalYearId,
    required this.id,
    required this.number,
    required this.startDate,
    required this.status,
  });
  
  factory FiscalPeriod.fromJson(Map<String, Object?> json) => _$FiscalPeriodFromJson(json);
  
  @JsonKey(name: 'end_date')
  final DateTime endDate;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  final String id;
  final int number;
  @JsonKey(name: 'start_date')
  final DateTime startDate;

  /// open | closed | locked
  final String status;

  Map<String, Object?> toJson() => _$FiscalPeriodToJson(this);
}
