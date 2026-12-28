// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'warehouse_transfer_line_input.g.dart';

@JsonSerializable()
class WarehouseTransferLineInput {
  const WarehouseTransferLineInput({
    required this.fromLocationId,
    required this.productId,
    required this.quantity,
    this.lotId,
    this.serialUnitId,
  });
  
  factory WarehouseTransferLineInput.fromJson(Map<String, Object?> json) => _$WarehouseTransferLineInputFromJson(json);
  
  /// Where the goods are taken, in the warehouse they leave.
  @JsonKey(name: 'from_location_id')
  final String fromLocationId;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(name: 'product_id')
  final String productId;

  /// In the stock unit of the product.
  final String quantity;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  Map<String, Object?> toJson() => _$WarehouseTransferLineInputToJson(this);
}
