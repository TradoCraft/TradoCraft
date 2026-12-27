// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'warehouse_transfer_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WarehouseTransferLine _$WarehouseTransferLineFromJson(
  Map<String, dynamic> json,
) => WarehouseTransferLine(
  fromLocation: json['from_location'] as String,
  fromLocationId: json['from_location_id'] as String,
  id: json['id'] as String,
  lostQuantity: json['lost_quantity'] as String,
  openQuantity: json['open_quantity'] as String,
  productCode: json['product_code'] as String,
  productId: json['product_id'] as String,
  productName: json['product_name'] as String,
  quantity: json['quantity'] as String,
  receivedQuantity: json['received_quantity'] as String,
  returnedQuantity: json['returned_quantity'] as String,
  tracking: json['tracking'] as String,
  unit: json['unit'] as String,
  expiryDate: json['expiry_date'] == null
      ? null
      : DateTime.parse(json['expiry_date'] as String),
  lotId: json['lot_id'] as String?,
  lotNumber: json['lot_number'] as String?,
  serialNumber: json['serial_number'] as String?,
  serialUnitId: json['serial_unit_id'] as String?,
);

Map<String, dynamic> _$WarehouseTransferLineToJson(
  WarehouseTransferLine instance,
) => <String, dynamic>{
  'expiry_date': ?instance.expiryDate?.toIso8601String(),
  'from_location': instance.fromLocation,
  'from_location_id': instance.fromLocationId,
  'id': instance.id,
  'lost_quantity': instance.lostQuantity,
  'lot_id': ?instance.lotId,
  'lot_number': ?instance.lotNumber,
  'open_quantity': instance.openQuantity,
  'product_code': instance.productCode,
  'product_id': instance.productId,
  'product_name': instance.productName,
  'quantity': instance.quantity,
  'received_quantity': instance.receivedQuantity,
  'returned_quantity': instance.returnedQuantity,
  'serial_number': ?instance.serialNumber,
  'serial_unit_id': ?instance.serialUnitId,
  'tracking': instance.tracking,
  'unit': instance.unit,
};
