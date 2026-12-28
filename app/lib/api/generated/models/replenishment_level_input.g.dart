// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'replenishment_level_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReplenishmentLevelInput _$ReplenishmentLevelInputFromJson(
  Map<String, dynamic> json,
) => ReplenishmentLevelInput(
  locationId: json['location_id'] as String,
  maxQuantity: json['max_quantity'] as String,
  minQuantity: json['min_quantity'] as String,
  productId: json['product_id'] as String,
);

Map<String, dynamic> _$ReplenishmentLevelInputToJson(
  ReplenishmentLevelInput instance,
) => <String, dynamic>{
  'location_id': instance.locationId,
  'max_quantity': instance.maxQuantity,
  'min_quantity': instance.minQuantity,
  'product_id': instance.productId,
};
