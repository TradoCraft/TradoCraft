// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'serial_count.g.dart';

@JsonSerializable()
class SerialCount {
  const SerialCount({
    required this.createdAt,
    required this.createdByName,
    required this.foundCount,
    required this.id,
    required this.location,
    required this.locationId,
    required this.note,
    required this.number,
    required this.status,
    this.closedAt,
    this.expectedCount,
    this.productCode,
    this.productId,
  });
  
  factory SerialCount.fromJson(Map<String, Object?> json) => _$SerialCountFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'closed_at')
  final DateTime? closedAt;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'created_by_name')
  final String createdByName;

  /// Units the system had at the location when the count started. Left out while the count is.
  /// open, unless the reader has `inventory.admin`.
  @JsonKey(includeIfNull: false,name: 'expected_count')
  final int? expectedCount;

  /// Units that were scanned.
  @JsonKey(name: 'found_count')
  final int foundCount;
  final String id;

  /// Warehouse and location code.
  final String location;
  @JsonKey(name: 'location_id')
  final String locationId;
  final String note;
  final String number;
  @JsonKey(includeIfNull: false,name: 'product_code')
  final String? productCode;

  /// Only the units of this product.
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;

  /// counting | posted | cancelled
  final String status;

  Map<String, Object?> toJson() => _$SerialCountToJson(this);
}
