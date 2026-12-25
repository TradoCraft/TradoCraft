// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pick_list_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PickListLine _$PickListLineFromJson(Map<String, dynamic> json) => PickListLine(
  customerName: json['customer_name'] as String,
  deliveryNoteId: json['delivery_note_id'] as String,
  deliveryNoteNumber: json['delivery_note_number'] as String,
  id: json['id'] as String,
  location: json['location'] as String,
  locationId: json['location_id'] as String,
  productCode: json['product_code'] as String,
  productId: json['product_id'] as String,
  productName: json['product_name'] as String,
  quantity: json['quantity'] as String,
  reallocatedQuantity: json['reallocated_quantity'] as String,
  shortNote: json['short_note'] as String,
  status: json['status'] as String,
  tracking: json['tracking'] as String,
  unit: json['unit'] as String,
  zone: json['zone'] as String,
  lotId: json['lot_id'] as String?,
  lotNumber: json['lot_number'] as String?,
  pickedAt: json['picked_at'] == null
      ? null
      : DateTime.parse(json['picked_at'] as String),
  pickedQuantity: json['picked_quantity'] as String?,
  serialNumber: json['serial_number'] as String?,
  serialUnitId: json['serial_unit_id'] as String?,
  shortReason: json['short_reason'] as String?,
);

Map<String, dynamic> _$PickListLineToJson(PickListLine instance) =>
    <String, dynamic>{
      'customer_name': instance.customerName,
      'delivery_note_id': instance.deliveryNoteId,
      'delivery_note_number': instance.deliveryNoteNumber,
      'id': instance.id,
      'location': instance.location,
      'location_id': instance.locationId,
      'lot_id': ?instance.lotId,
      'lot_number': ?instance.lotNumber,
      'picked_at': ?instance.pickedAt?.toIso8601String(),
      'picked_quantity': ?instance.pickedQuantity,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'quantity': instance.quantity,
      'reallocated_quantity': instance.reallocatedQuantity,
      'serial_number': ?instance.serialNumber,
      'serial_unit_id': ?instance.serialUnitId,
      'short_note': instance.shortNote,
      'short_reason': ?instance.shortReason,
      'status': instance.status,
      'tracking': instance.tracking,
      'unit': instance.unit,
      'zone': instance.zone,
    };
