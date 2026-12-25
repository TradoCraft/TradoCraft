// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'delivery_package.dart';
import 'packing_line.dart';

part 'packing.g.dart';

/// The packages of a delivery note and what is still to pack.
@JsonSerializable()
class Packing {
  const Packing({
    required this.carrier,
    required this.complete,
    required this.customerName,
    required this.deliveryNoteId,
    required this.deliveryNoteNumber,
    required this.lines,
    required this.packages,
    required this.status,
    required this.trackingNumber,
  });
  
  factory Packing.fromJson(Map<String, Object?> json) => _$PackingFromJson(json);
  
  final String carrier;

  /// Everything on the note is in a package.
  final bool complete;
  @JsonKey(name: 'customer_name')
  final String customerName;
  @JsonKey(name: 'delivery_note_id')
  final String deliveryNoteId;
  @JsonKey(name: 'delivery_note_number')
  final String deliveryNoteNumber;
  final List<PackingLine> lines;
  final List<DeliveryPackage> packages;

  /// planned | shipped | cancelled
  final String status;
  @JsonKey(name: 'tracking_number')
  final String trackingNumber;

  Map<String, Object?> toJson() => _$PackingToJson(this);
}
