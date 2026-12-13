// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'receive_goods_line_input.dart';

part 'receive_goods_input.g.dart';

/// Payload to book a goods receipt against a purchase order.
@JsonSerializable()
class ReceiveGoodsInput {
  const ReceiveGoodsInput({
    required this.lines,
    required this.locationId,
    required this.warehouseId,
    this.carrier,
    this.id,
    this.notes,
    this.supplierDeliveryNote,
    this.trackingNumber,
  });
  
  factory ReceiveGoodsInput.fromJson(Map<String, Object?> json) => _$ReceiveGoodsInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final String? carrier;

  /// Chosen by the client so that a retry is safe.
  /// A retry with the id and content of a receipt already booked on this order returns that receipt (200).
  /// A retry with that id and other content is a 409 with the code `receipt_already_booked`.
  /// Without an id every call books a new receipt.
  @JsonKey(includeIfNull: false)
  final String? id;
  final List<ReceiveGoodsLineInput> lines;
  @JsonKey(name: 'location_id')
  final String locationId;
  @JsonKey(includeIfNull: false)
  final String? notes;
  @JsonKey(includeIfNull: false,name: 'supplier_delivery_note')
  final String? supplierDeliveryNote;
  @JsonKey(includeIfNull: false,name: 'tracking_number')
  final String? trackingNumber;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  Map<String, Object?> toJson() => _$ReceiveGoodsInputToJson(this);
}
