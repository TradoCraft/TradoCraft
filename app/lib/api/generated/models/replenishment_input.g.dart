// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'replenishment_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReplenishmentInput _$ReplenishmentInputFromJson(Map<String, dynamic> json) =>
    ReplenishmentInput(
      fromLocationId: json['from_location_id'] as String,
      id: json['id'] as String,
      productId: json['product_id'] as String,
      quantity: json['quantity'] as String,
      toLocationId: json['to_location_id'] as String,
      lotId: json['lot_id'] as String?,
      serialUnitId: json['serial_unit_id'] as String?,
    );

Map<String, dynamic> _$ReplenishmentInputToJson(ReplenishmentInput instance) =>
    <String, dynamic>{
      'from_location_id': instance.fromLocationId,
      'id': instance.id,
      'lot_id': ?instance.lotId,
      'product_id': instance.productId,
      'quantity': instance.quantity,
      'serial_unit_id': ?instance.serialUnitId,
      'to_location_id': instance.toLocationId,
    };
