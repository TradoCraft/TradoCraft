// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'warehouse_transfer_line_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WarehouseTransferLineInput _$WarehouseTransferLineInputFromJson(
  Map<String, dynamic> json,
) => WarehouseTransferLineInput(
  fromLocationId: json['from_location_id'] as String,
  productId: json['product_id'] as String,
  quantity: json['quantity'] as String,
  lotId: json['lot_id'] as String?,
  serialUnitId: json['serial_unit_id'] as String?,
);

Map<String, dynamic> _$WarehouseTransferLineInputToJson(
  WarehouseTransferLineInput instance,
) => <String, dynamic>{
  'from_location_id': instance.fromLocationId,
  'lot_id': ?instance.lotId,
  'product_id': instance.productId,
  'quantity': instance.quantity,
  'serial_unit_id': ?instance.serialUnitId,
};
