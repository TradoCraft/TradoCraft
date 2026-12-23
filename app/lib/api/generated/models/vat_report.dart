// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'vat_grid.dart';
import 'vat_untagged.dart';

part 'vat_report.g.dart';

@JsonSerializable()
class VatReport {
  const VatReport({
    required this.currency,
    required this.fiscalYearId,
    required this.fromDate,
    required this.grids,
    required this.toDate,
    required this.untagged,
  });
  
  factory VatReport.fromJson(Map<String, Object?> json) => _$VatReportFromJson(json);
  
  final String currency;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  @JsonKey(name: 'from_date')
  final DateTime fromDate;

  /// By tag. A line with several tags counts in each.
  final List<VatGrid> grids;
  @JsonKey(name: 'to_date')
  final DateTime toDate;

  /// Lines on VAT accounts that are in no grid: a VAT mapping without tags, or an entry made by.
  /// hand, such as the payment of the VAT.
  final List<VatUntagged> untagged;

  Map<String, Object?> toJson() => _$VatReportToJson(this);
}
