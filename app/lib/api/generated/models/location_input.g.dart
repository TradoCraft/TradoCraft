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
      name: json['name'] as String?,
      pickSequence: (json['pick_sequence'] as num?)?.toInt(),
      warehouseId: json['warehouse_id'] as String?,
      zone: json['zone'] as String?,
    );

Map<String, dynamic> _$LocationInputToJson(LocationInput instance) =>
    <String, dynamic>{
      'active': ?instance.active,
      'barcode': ?instance.barcode,
      'code': instance.code,
      'name': ?instance.name,
      'pick_sequence': ?instance.pickSequence,
      'warehouse_id': ?instance.warehouseId,
      'zone': ?instance.zone,
    };
