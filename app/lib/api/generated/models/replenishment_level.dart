// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'replenishment_level.g.dart';

/// How much of a product a picking location should hold.
@JsonSerializable()
class ReplenishmentLevel {
  const ReplenishmentLevel({
    required this.id,
    required this.location,
    required this.locationId,
    required this.maxQuantity,
    required this.minQuantity,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.unit,
    required this.warehouseId,
  });
  
  factory ReplenishmentLevel.fromJson(Map<String, Object?> json) => _$ReplenishmentLevelFromJson(json);
  
  final String id;

  /// `WAREHOUSE/LOCATION`
  final String location;
  @JsonKey(name: 'location_id')
  final String locationId;
  @JsonKey(name: 'max_quantity')
  final String maxQuantity;
  @JsonKey(name: 'min_quantity')
  final String minQuantity;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  final String unit;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  Map<String, Object?> toJson() => _$ReplenishmentLevelToJson(this);
}
