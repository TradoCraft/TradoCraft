// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'location.g.dart';

@JsonSerializable()
class Location {
  const Location({
    required this.active,
    required this.barcode,
    required this.code,
    required this.id,
    required this.mixedLots,
    required this.mixedProducts,
    required this.name,
    required this.pickSequence,
    required this.purpose,
    required this.warehouseId,
    required this.zone,
    this.maxQuantity,
    this.maxVolumeM3,
    this.maxWeightKg,
  });
  
  factory Location.fromJson(Map<String, Object?> json) => _$LocationFromJson(json);
  
  final bool active;

  /// What a scanner reads on the location label (ADR 0125); unique in the company. Defaults to.
  /// `<warehouse code>-<location code>`.
  final String barcode;
  final String code;
  final String id;

  /// The most stock units it takes, of all products together; put-away keeps to it.
  @JsonKey(includeIfNull: false,name: 'max_quantity')
  final String? maxQuantity;
  @JsonKey(includeIfNull: false,name: 'max_volume_m3')
  final String? maxVolumeM3;
  @JsonKey(includeIfNull: false,name: 'max_weight_kg')
  final String? maxWeightKg;

  /// Put-away may add a lot to another lot of the same product.
  @JsonKey(name: 'mixed_lots')
  final bool mixedLots;

  /// Put-away may add a product to another one.
  @JsonKey(name: 'mixed_products')
  final bool mixedProducts;
  final String name;

  /// The place of the location on the walk through the warehouse: a pick list is sorted by it.
  /// 0: no place, such locations come last.
  @JsonKey(name: 'pick_sequence')
  final int pickSequence;

  /// What the location is for: receiving | storage | picking | packing | shipping | quarantine.
  /// Goods in `receiving` wait to be put away; stock in `quarantine` cannot be reserved, shipped.
  /// or used (ADR 0154).
  final String purpose;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  /// The zone of the warehouse the location is in; empty when zones are not used.
  final String zone;

  Map<String, Object?> toJson() => _$LocationToJson(this);
}
