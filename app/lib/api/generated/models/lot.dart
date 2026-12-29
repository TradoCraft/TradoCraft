// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'lot.g.dart';

@JsonSerializable()
class Lot {
  const Lot({
    required this.id,
    required this.lotNumber,
    required this.notes,
    required this.onHand,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.reserved,
    required this.status,
    required this.statusReason,
    required this.unit,
    this.expiryDate,
  });
  
  factory Lot.fromJson(Map<String, Object?> json) => _$LotFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'expiry_date')
  final DateTime? expiryDate;
  final String id;
  @JsonKey(name: 'lot_number')
  final String lotNumber;
  final String notes;
  @JsonKey(name: 'on_hand')
  final String onHand;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  /// Reserved for orders and production. In a lot that is not available these reservations.
  /// cover nothing: reserve again to take other stock.
  final String reserved;

  /// available | quarantine (being checked) | blocked (rejected). Only stock of an available lot.
  /// can be reserved, shipped or used.
  final String status;

  /// Why it has this status.
  @JsonKey(name: 'status_reason')
  final String statusReason;
  final String unit;

  Map<String, Object?> toJson() => _$LotToJson(this);
}
