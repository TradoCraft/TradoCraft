// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'location.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Location _$LocationFromJson(Map<String, dynamic> json) => Location(
  active: json['active'] as bool,
  barcode: json['barcode'] as String,
  code: json['code'] as String,
  id: json['id'] as String,
  name: json['name'] as String,
  pickSequence: (json['pick_sequence'] as num).toInt(),
  warehouseId: json['warehouse_id'] as String,
  zone: json['zone'] as String,
);

Map<String, dynamic> _$LocationToJson(Location instance) => <String, dynamic>{
  'active': instance.active,
  'barcode': instance.barcode,
  'code': instance.code,
  'id': instance.id,
  'name': instance.name,
  'pick_sequence': instance.pickSequence,
  'warehouse_id': instance.warehouseId,
  'zone': instance.zone,
};
