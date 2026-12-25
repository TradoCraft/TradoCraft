// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'pick_list_line.g.dart';

@JsonSerializable()
class PickListLine {
  const PickListLine({
    required this.customerName,
    required this.deliveryNoteId,
    required this.deliveryNoteNumber,
    required this.id,
    required this.location,
    required this.locationId,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.quantity,
    required this.reallocatedQuantity,
    required this.shortNote,
    required this.status,
    required this.tracking,
    required this.unit,
    required this.zone,
    this.lotId,
    this.lotNumber,
    this.pickedAt,
    this.pickedQuantity,
    this.serialNumber,
    this.serialUnitId,
    this.shortReason,
  });
  
  factory PickListLine.fromJson(Map<String, Object?> json) => _$PickListLineFromJson(json);
  
  @JsonKey(name: 'customer_name')
  final String customerName;
  @JsonKey(name: 'delivery_note_id')
  final String deliveryNoteId;
  @JsonKey(name: 'delivery_note_number')
  final String deliveryNoteNumber;
  final String id;
  final String location;
  @JsonKey(name: 'location_id')
  final String locationId;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(includeIfNull: false,name: 'lot_number')
  final String? lotNumber;
  @JsonKey(includeIfNull: false,name: 'picked_at')
  final DateTime? pickedAt;
  @JsonKey(includeIfNull: false,name: 'picked_quantity')
  final String? pickedQuantity;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  /// What has to be picked, in the stock unit.
  final String quantity;

  /// The part of the shortage that was found elsewhere and added to the list.
  @JsonKey(name: 'reallocated_quantity')
  final String reallocatedQuantity;
  @JsonKey(includeIfNull: false,name: 'serial_number')
  final String? serialNumber;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;
  @JsonKey(name: 'short_note')
  final String shortNote;

  /// not_found | too_few | damaged | other
  @JsonKey(includeIfNull: false,name: 'short_reason')
  final String? shortReason;

  /// open | picked | short | released (the list was closed first) | cancelled (the delivery.
  /// note or its order was cancelled).
  final String status;

  /// none | serial | lot
  final String tracking;
  final String unit;
  final String zone;

  Map<String, Object?> toJson() => _$PickListLineToJson(this);
}
