// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'product_stock.g.dart';

/// Stock of one product over all locations.
@JsonSerializable()
class ProductStock {
  const ProductStock({
    required this.available,
    required this.barcodes,
    required this.belowReorder,
    required this.code,
    required this.inTransit,
    required this.inVans,
    required this.name,
    required this.onHand,
    required this.productId,
    required this.reserved,
    required this.tracking,
    required this.unit,
    this.leadTimeDays,
    this.reorderMax,
    this.reorderMin,
  });
  
  factory ProductStock.fromJson(Map<String, Object?> json) => _$ProductStockFromJson(json);
  
  /// On hand minus reserved and minus what is in quarantine or in blocked lots.
  final String available;

  /// The barcodes of the product, the main one first.
  final List<String> barcodes;

  /// Available and what is on its way to a warehouse are together below the reorder minimum.
  @JsonKey(name: 'below_reorder')
  final bool belowReorder;
  final String code;

  /// On its way between warehouses (or to the chosen warehouse); not part of the other numbers.
  @JsonKey(name: 'in_transit')
  final String inTransit;

  /// In service vans; not part of the other numbers unless a van is chosen.
  @JsonKey(name: 'in_vans')
  final String inVans;
  @JsonKey(includeIfNull: false,name: 'lead_time_days')
  final int? leadTimeDays;
  final String name;

  /// In the warehouses (or in the chosen warehouse).
  @JsonKey(name: 'on_hand')
  final String onHand;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(includeIfNull: false,name: 'reorder_max')
  final String? reorderMax;
  @JsonKey(includeIfNull: false,name: 'reorder_min')
  final String? reorderMin;
  final String reserved;
  final String tracking;
  final String unit;

  Map<String, Object?> toJson() => _$ProductStockToJson(this);
}
