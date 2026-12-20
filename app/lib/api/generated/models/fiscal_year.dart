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
  });
  
  factory FiscalYear.fromJson(Map<String, Object?> json) => _$FiscalYearFromJson(json);
  
  @JsonKey(name: 'end_date')
  final DateTime endDate;
  final String id;
  final String name;
  final List<FiscalPeriod> periods;
  @JsonKey(name: 'start_date')
  final DateTime startDate;

  Map<String, Object?> toJson() => _$FiscalYearToJson(this);
}
