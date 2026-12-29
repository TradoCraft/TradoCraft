// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'mrp_forecast.g.dart';

/// What the company expects to sell of a product in a period.
@JsonSerializable()
class MrpForecast {
  const MrpForecast({
    required this.id,
    required this.notes,
    required this.periodEnd,
    required this.periodStart,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.quantity,
    required this.remaining,
    required this.sold,
  });
  
  factory MrpForecast.fromJson(Map<String, Object?> json) => _$MrpForecastFromJson(json);
  
  final String id;
  final String notes;

  /// The last day, included.
  @JsonKey(name: 'period_end')
  final DateTime periodEnd;
  @JsonKey(name: 'period_start')
  final DateTime periodStart;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  final String quantity;

  /// What is still expected: the quantity less what was sold, at least 0.
  final String remaining;

  /// On confirmed orders due in the period, shipped or not.
  final String sold;

  Map<String, Object?> toJson() => _$MrpForecastToJson(this);
}
