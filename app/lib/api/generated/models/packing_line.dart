// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'packing_line.g.dart';

/// A line of the delivery note with how much of it is packed.
@JsonSerializable()
class PackingLine {
  const PackingLine({
    required this.deliveryNoteLineId,
    required this.orderPosition,
    required this.packed,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.quantity,
    required this.toPick,
    required this.tracking,
    required this.unit,
    this.lotId,
    this.lotNumber,
    this.serialNumber,
    this.serialUnitId,
  });
  
  factory PackingLine.fromJson(Map<String, Object?> json) => _$PackingLineFromJson(json);
  
  @JsonKey(name: 'delivery_note_line_id')
  final String deliveryNoteLineId;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(includeIfNull: false,name: 'lot_number')
  final String? lotNumber;
  @JsonKey(name: 'order_position')
  final int orderPosition;

  /// What is in the packages together.
  final String packed;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  final String quantity;
  @JsonKey(includeIfNull: false,name: 'serial_number')
  final String? serialNumber;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  /// Still to be picked on an open pick list: it cannot be packed yet.
  @JsonKey(name: 'to_pick')
  final bool toPick;

  /// none | serial | lot
  final String tracking;
  final String unit;

  Map<String, Object?> toJson() => _$PackingLineToJson(this);
}
