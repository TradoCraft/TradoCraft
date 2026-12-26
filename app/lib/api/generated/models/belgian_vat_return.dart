// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'belgian_vat_grid.dart';
import 'belgian_vat_problem.dart';

part 'belgian_vat_return.g.dart';

@JsonSerializable()
class BelgianVatReturn {
  const BelgianVatReturn({
    required this.balance,
    required this.currency,
    required this.deductible,
    required this.due,
    required this.fiscalYearId,
    required this.fromDate,
    required this.grids,
    required this.problems,
    required this.toDate,
  });
  
  factory BelgianVatReturn.fromJson(Map<String, Object?> json) => _$BelgianVatReturnFromJson(json);
  
  /// 71 when positive (to pay), 72 when negative (to get back).
  final String balance;
  final String currency;

  /// The VAT to deduct: 59 + 62 + 64.
  final String deductible;

  /// The VAT owed: 54 + 55 + 56 + 57 + 61 + 63.
  final String due;
  @JsonKey(name: 'fiscal_year_id')
  final String fiscalYearId;
  @JsonKey(name: 'from_date')
  final DateTime fromDate;

  /// The grids that are not zero, in the order of the form.
  final List<BelgianVatGrid> grids;
  final List<BelgianVatProblem> problems;
  @JsonKey(name: 'to_date')
  final DateTime toDate;

  Map<String, Object?> toJson() => _$BelgianVatReturnToJson(this);
}
