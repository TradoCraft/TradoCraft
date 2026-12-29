// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'recall.g.dart';

@JsonSerializable()
class Recall {
  const Recall({
    required this.createdAt,
    required this.createdByName,
    required this.customerCount,
    required this.handledCount,
    required this.id,
    required this.itemNumber,
    required this.itemStatus,
    required this.number,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.reason,
    required this.status,
    this.closedAt,
    this.closedByName,
    this.lotId,
    this.serialUnitId,
  });
  
  factory Recall.fromJson(Map<String, Object?> json) => _$RecallFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'closed_at')
  final DateTime? closedAt;
  @JsonKey(includeIfNull: false,name: 'closed_by_name')
  final String? closedByName;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'created_by_name')
  final String createdByName;
  @JsonKey(name: 'customer_count')
  final int customerCount;

  /// Customers who were dealt with.
  @JsonKey(name: 'handled_count')
  final int handledCount;
  final String id;

  /// The lot or serial number.
  @JsonKey(name: 'item_number')
  final String itemNumber;

  /// The quality of the lot (available | quarantine | blocked), or the status of the unit.
  @JsonKey(name: 'item_status')
  final String itemStatus;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  final String number;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  final String reason;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  /// open | closed
  final String status;

  Map<String, Object?> toJson() => _$RecallToJson(this);
}
