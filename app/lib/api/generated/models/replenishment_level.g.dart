// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'replenishment_level.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReplenishmentLevel _$ReplenishmentLevelFromJson(Map<String, dynamic> json) =>
    ReplenishmentLevel(
      id: json['id'] as String,
      location: json['location'] as String,
      locationId: json['location_id'] as String,
      maxQuantity: json['max_quantity'] as String,
      minQuantity: json['min_quantity'] as String,
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
      unit: json['unit'] as String,
      warehouseId: json['warehouse_id'] as String,
    );

Map<String, dynamic> _$ReplenishmentLevelToJson(ReplenishmentLevel instance) =>
    <String, dynamic>{
      'id': instance.id,
      'location': instance.location,
      'location_id': instance.locationId,
      'max_quantity': instance.maxQuantity,
      'min_quantity': instance.minQuantity,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'unit': instance.unit,
      'warehouse_id': instance.warehouseId,
    };
