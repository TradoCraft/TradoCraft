// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'location_input.g.dart';

@JsonSerializable()
class LocationInput {
  const LocationInput({
    required this.code,
    this.active,
    this.barcode,
    this.maxQuantity,
    this.maxVolumeM3,
    this.maxWeightKg,
    this.mixedLots,
    this.mixedProducts,
    this.name,
    this.pickSequence,
    this.purpose,
    this.warehouseId,
    this.zone,
  });
  
  factory LocationInput.fromJson(Map<String, Object?> json) => _$LocationInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;

  /// The code to scan. Omitted or blank: the default when creating, unchanged when updating.
  @JsonKey(includeIfNull: false)
  final String? barcode;
  final String code;

  /// The most stock units it takes. Omitted: no limit when creating, unchanged when updating;.
  /// 0 takes the limit away. The same goes for the weight and the volume.
  @JsonKey(includeIfNull: false,name: 'max_quantity')
  final String? maxQuantity;
  @JsonKey(includeIfNull: false,name: 'max_volume_m3')
  final String? maxVolumeM3;
  @JsonKey(includeIfNull: false,name: 'max_weight_kg')
  final String? maxWeightKg;
  @JsonKey(includeIfNull: false,name: 'mixed_lots')
  final bool? mixedLots;

  /// Omitted: true when creating, unchanged when updating.
  @JsonKey(includeIfNull: false,name: 'mixed_products')
  final bool? mixedProducts;
  @JsonKey(includeIfNull: false)
  final String? name;

  /// The place on the walk through the warehouse, 0 for none. Omitted: 0 when creating,.
  /// unchanged when updating.
  @JsonKey(includeIfNull: false,name: 'pick_sequence')
  final int? pickSequence;

  /// receiving | storage | picking | packing | shipping | quarantine. Omitted: storage when.
  /// creating, unchanged when updating.
  @JsonKey(includeIfNull: false)
  final String? purpose;

  /// Required when creating.
  @JsonKey(includeIfNull: false,name: 'warehouse_id')
  final String? warehouseId;

  /// At most 40 characters. Omitted: none when creating, unchanged when updating; blank clears it.
  @JsonKey(includeIfNull: false)
  final String? zone;

  Map<String, Object?> toJson() => _$LocationInputToJson(this);
}
