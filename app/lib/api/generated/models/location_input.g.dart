// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'location_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LocationInput _$LocationInputFromJson(Map<String, dynamic> json) =>
    LocationInput(
      code: json['code'] as String,
      active: json['active'] as bool?,
      barcode: json['barcode'] as String?,
      maxQuantity: json['max_quantity'] as String?,
      maxVolumeM3: json['max_volume_m3'] as String?,
      maxWeightKg: json['max_weight_kg'] as String?,
      mixedLots: json['mixed_lots'] as bool?,
      mixedProducts: json['mixed_products'] as bool?,
      name: json['name'] as String?,
      pickSequence: (json['pick_sequence'] as num?)?.toInt(),
      purpose: json['purpose'] as String?,
      warehouseId: json['warehouse_id'] as String?,
      zone: json['zone'] as String?,
    );

Map<String, dynamic> _$LocationInputToJson(LocationInput instance) =>
    <String, dynamic>{
      'active': ?instance.active,
      'barcode': ?instance.barcode,
      'code': instance.code,
      'max_quantity': ?instance.maxQuantity,
      'max_volume_m3': ?instance.maxVolumeM3,
      'max_weight_kg': ?instance.maxWeightKg,
      'mixed_lots': ?instance.mixedLots,
      'mixed_products': ?instance.mixedProducts,
      'name': ?instance.name,
      'pick_sequence': ?instance.pickSequence,
      'purpose': ?instance.purpose,
      'warehouse_id': ?instance.warehouseId,
      'zone': ?instance.zone,
    };
