// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'count_plan_input.g.dart';

@JsonSerializable()
class CountPlanInput {
  const CountPlanInput({
    required this.aDays,
    required this.aShare,
    required this.active,
    required this.bDays,
    required this.bShare,
    required this.cDays,
    required this.periodMonths,
    this.tolerancePercent,
    this.toleranceValue,
  });
  
  factory CountPlanInput.fromJson(Map<String, Object?> json) => _$CountPlanInputFromJson(json);
  
  /// Class A is counted once in this many days (1 to 1095).
  @JsonKey(name: 'a_days')
  final int aDays;

  /// The products that together make up this percentage of the value are class A.
  @JsonKey(name: 'a_share')
  final String aShare;

  /// Whether the worker makes counts.
  final bool active;
  @JsonKey(name: 'b_days')
  final int bDays;

  /// The products after those, up to this percentage, are class B; the rest is class C.
  @JsonKey(name: 'b_share')
  final String bShare;
  @JsonKey(name: 'c_days')
  final int cDays;

  /// How many months back the use of the products is looked at (1 to 36).
  @JsonKey(name: 'period_months')
  final int periodMonths;

  /// A difference above this percentage of the stock is counted a second time; null: not looked at.
  @JsonKey(includeIfNull: false,name: 'tolerance_percent')
  final String? tolerancePercent;

  /// The same for the value of the difference, in the company currency.
  @JsonKey(includeIfNull: false,name: 'tolerance_value')
  final String? toleranceValue;

  Map<String, Object?> toJson() => _$CountPlanInputToJson(this);
}
