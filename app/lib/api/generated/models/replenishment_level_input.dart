// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'replenishment_level_input.g.dart';

/// One per product and location.
@JsonSerializable()
class ReplenishmentLevelInput {
  const ReplenishmentLevelInput({
    required this.locationId,
    required this.maxQuantity,
    required this.minQuantity,
    required this.productId,
  });
  
  factory ReplenishmentLevelInput.fromJson(Map<String, Object?> json) => _$ReplenishmentLevelInputFromJson(json);
  
  /// A picking location.
  @JsonKey(name: 'location_id')
  final String locationId;

  /// Up to this; at least the minimum.
  @JsonKey(name: 'max_quantity')
  final String maxQuantity;

  /// Below this the location is filled, in the stock unit of the product.
  @JsonKey(name: 'min_quantity')
  final String minQuantity;
  @JsonKey(name: 'product_id')
  final String productId;

  Map<String, Object?> toJson() => _$ReplenishmentLevelInputToJson(this);
}
