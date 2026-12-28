// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'warehouse_transfer_line.g.dart';

@JsonSerializable()
class WarehouseTransferLine {
  const WarehouseTransferLine({
    required this.fromLocation,
    required this.fromLocationId,
    required this.id,
    required this.lostQuantity,
    required this.openQuantity,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.quantity,
    required this.receivedQuantity,
    required this.returnedQuantity,
    required this.tracking,
    required this.unit,
    this.expiryDate,
    this.lotId,
    this.lotNumber,
    this.serialNumber,
    this.serialUnitId,
  });
  
  factory WarehouseTransferLine.fromJson(Map<String, Object?> json) => _$WarehouseTransferLineFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'expiry_date')
  final DateTime? expiryDate;
  @JsonKey(name: 'from_location')
  final String fromLocation;
  @JsonKey(name: 'from_location_id')
  final String fromLocationId;
  final String id;

  /// Written off: it never arrived.
  @JsonKey(name: 'lost_quantity')
  final String lostQuantity;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(includeIfNull: false,name: 'lot_number')
  final String? lotNumber;

  /// Still on its way; 0 for a draft.
  @JsonKey(name: 'open_quantity')
  final String openQuantity;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  /// In the stock unit; once the transfer is sent, what was sent.
  final String quantity;
  @JsonKey(name: 'received_quantity')
  final String receivedQuantity;

  /// Went back to the warehouse it came from.
  @JsonKey(name: 'returned_quantity')
  final String returnedQuantity;
  @JsonKey(includeIfNull: false,name: 'serial_number')
  final String? serialNumber;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  /// none | lot | serial
  final String tracking;
  final String unit;

  Map<String, Object?> toJson() => _$WarehouseTransferLineToJson(this);
}
