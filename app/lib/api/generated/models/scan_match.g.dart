// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'scan_match.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ScanMatch _$ScanMatchFromJson(Map<String, dynamic> json) => ScanMatch(
  id: json['id'] as String,
  kind: json['kind'] as String,
  label: json['label'] as String,
  deliveryNoteId: json['delivery_note_id'] as String?,
  expiryDate: json['expiry_date'] == null
      ? null
      : DateTime.parse(json['expiry_date'] as String),
  locationId: json['location_id'] as String?,
  lotId: json['lot_id'] as String?,
  lotNumber: json['lot_number'] as String?,
  number: json['number'] as String?,
  productCode: json['product_code'] as String?,
  productId: json['product_id'] as String?,
  productName: json['product_name'] as String?,
  quantity: json['quantity'] as String?,
  serialNumber: json['serial_number'] as String?,
  serialUnitId: json['serial_unit_id'] as String?,
  status: json['status'] as String?,
  tracking: json['tracking'] as String?,
  unit: json['unit'] as String?,
  uomCode: json['uom_code'] as String?,
  warehouseId: json['warehouse_id'] as String?,
);

Map<String, dynamic> _$ScanMatchToJson(ScanMatch instance) => <String, dynamic>{
  'delivery_note_id': ?instance.deliveryNoteId,
  'expiry_date': ?instance.expiryDate?.toIso8601String(),
  'id': instance.id,
  'kind': instance.kind,
  'label': instance.label,
  'location_id': ?instance.locationId,
  'lot_id': ?instance.lotId,
  'lot_number': ?instance.lotNumber,
  'number': ?instance.number,
  'product_code': ?instance.productCode,
  'product_id': ?instance.productId,
  'product_name': ?instance.productName,
  'quantity': ?instance.quantity,
  'serial_number': ?instance.serialNumber,
  'serial_unit_id': ?instance.serialUnitId,
  'status': ?instance.status,
  'tracking': ?instance.tracking,
  'unit': ?instance.unit,
  'uom_code': ?instance.uomCode,
  'warehouse_id': ?instance.warehouseId,
};
