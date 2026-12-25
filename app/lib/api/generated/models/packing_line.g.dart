// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'packing_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PackingLine _$PackingLineFromJson(Map<String, dynamic> json) => PackingLine(
  deliveryNoteLineId: json['delivery_note_line_id'] as String,
  orderPosition: (json['order_position'] as num).toInt(),
  packed: json['packed'] as String,
  productCode: json['product_code'] as String,
  productId: json['product_id'] as String,
  productName: json['product_name'] as String,
  quantity: json['quantity'] as String,
  toPick: json['to_pick'] as bool,
  tracking: json['tracking'] as String,
  unit: json['unit'] as String,
  lotId: json['lot_id'] as String?,
  lotNumber: json['lot_number'] as String?,
  serialNumber: json['serial_number'] as String?,
  serialUnitId: json['serial_unit_id'] as String?,
);

Map<String, dynamic> _$PackingLineToJson(PackingLine instance) =>
    <String, dynamic>{
      'delivery_note_line_id': instance.deliveryNoteLineId,
      'lot_id': ?instance.lotId,
      'lot_number': ?instance.lotNumber,
      'order_position': instance.orderPosition,
      'packed': instance.packed,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'quantity': instance.quantity,
      'serial_number': ?instance.serialNumber,
      'serial_unit_id': ?instance.serialUnitId,
      'to_pick': instance.toPick,
      'tracking': instance.tracking,
      'unit': instance.unit,
    };
