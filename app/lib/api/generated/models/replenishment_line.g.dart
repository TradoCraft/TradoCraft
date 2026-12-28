// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'replenishment_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReplenishmentLine _$ReplenishmentLineFromJson(Map<String, dynamic> json) =>
    ReplenishmentLine(
      levelId: json['level_id'] as String,
      location: json['location'] as String,
      locationId: json['location_id'] as String,
      maxQuantity: json['max_quantity'] as String,
      minQuantity: json['min_quantity'] as String,
      noRoom: json['no_room'] as bool,
      onHand: json['on_hand'] as String,
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
      proposals: (json['proposals'] as List<dynamic>)
          .map((e) => ReplenishmentProposal.fromJson(e as Map<String, dynamic>))
          .toList(),
      quantity: json['quantity'] as String,
      tracking: json['tracking'] as String,
      unit: json['unit'] as String,
    );

Map<String, dynamic> _$ReplenishmentLineToJson(ReplenishmentLine instance) =>
    <String, dynamic>{
      'level_id': instance.levelId,
      'location': instance.location,
      'location_id': instance.locationId,
      'max_quantity': instance.maxQuantity,
      'min_quantity': instance.minQuantity,
      'no_room': instance.noRoom,
      'on_hand': instance.onHand,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'proposals': instance.proposals,
      'quantity': instance.quantity,
      'tracking': instance.tracking,
      'unit': instance.unit,
    };
