// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'count_plan_class.dart';

part 'count_plan.g.dart';

@JsonSerializable()
class CountPlan {
  const CountPlan({
    required this.aDays,
    required this.aShare,
    required this.active,
    required this.bDays,
    required this.bShare,
    required this.cDays,
    required this.classes,
    required this.configured,
    required this.olderShare,
    required this.periodMonths,
    required this.unknownProducts,
    required this.warehouseId,
    this.classifiedOn,
    this.openCountId,
    this.openCountNumber,
    this.tolerancePercent,
    this.toleranceValue,
    this.updatedAt,
  });
  
  factory CountPlan.fromJson(Map<String, Object?> json) => _$CountPlanFromJson(json);
  
  @JsonKey(name: 'a_days')
  final int aDays;
  @JsonKey(name: 'a_share')
  final String aShare;
  final bool active;
  @JsonKey(name: 'b_days')
  final int bDays;
  @JsonKey(name: 'b_share')
  final String bShare;
  @JsonKey(name: 'c_days')
  final int cDays;
  final List<CountPlanClass> classes;

  /// The classes are worked out again every month and when the plan is saved.
  @JsonKey(includeIfNull: false,name: 'classified_on')
  final DateTime? classifiedOn;

  /// False when nothing was set up yet: the settings are then the usual ones.
  final bool configured;

  /// Percentage of the value from before average costing, at the standard cost of that time.
  @JsonKey(name: 'older_share')
  final String olderShare;

  /// The planned count that is open; no other is made until it is posted or cancelled.
  @JsonKey(includeIfNull: false,name: 'open_count_id')
  final String? openCountId;
  @JsonKey(includeIfNull: false,name: 'open_count_number')
  final String? openCountNumber;
  @JsonKey(name: 'period_months')
  final int periodMonths;
  @JsonKey(includeIfNull: false,name: 'tolerance_percent')
  final String? tolerancePercent;
  @JsonKey(includeIfNull: false,name: 'tolerance_value')
  final String? toleranceValue;

  /// Products with use that has no known cost, and no class set by hand.
  @JsonKey(name: 'unknown_products')
  final int unknownProducts;
  @JsonKey(includeIfNull: false,name: 'updated_at')
  final DateTime? updatedAt;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  Map<String, Object?> toJson() => _$CountPlanToJson(this);
}
