// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'serial_count_unit.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SerialCountUnit _$SerialCountUnitFromJson(Map<String, dynamic> json) =>
    SerialCountUnit(
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
      result: json['result'] as String,
      serialNumber: json['serial_number'] as String,
      serialUnitId: json['serial_unit_id'] as String,
      unitStatus: json['unit_status'] as String,
      action: json['action'] as String?,
      foundAt: json['found_at'] == null
          ? null
          : DateTime.parse(json['found_at'] as String),
      foundByName: json['found_by_name'] as String?,
      location: json['location'] as String?,
      movedTo: json['moved_to'] as String?,
    );

Map<String, dynamic> _$SerialCountUnitToJson(SerialCountUnit instance) =>
    <String, dynamic>{
      'action': ?instance.action,
      'found_at': ?instance.foundAt?.toIso8601String(),
      'found_by_name': ?instance.foundByName,
      'location': ?instance.location,
      'moved_to': ?instance.movedTo,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'result': instance.result,
      'serial_number': instance.serialNumber,
      'serial_unit_id': instance.serialUnitId,
      'unit_status': instance.unitStatus,
    };
