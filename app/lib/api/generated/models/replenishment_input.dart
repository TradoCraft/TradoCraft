// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'replenishment_input.g.dart';

@JsonSerializable()
class ReplenishmentInput {
  const ReplenishmentInput({
    required this.fromLocationId,
    required this.id,
    required this.productId,
    required this.quantity,
    required this.toLocationId,
    this.lotId,
    this.serialUnitId,
  });
  
  factory ReplenishmentInput.fromJson(Map<String, Object?> json) => _$ReplenishmentInputFromJson(json);
  
  /// A storage location.
  @JsonKey(name: 'from_location_id')
  final String fromLocationId;

  /// Chosen by the client; a retry with the same id changes nothing.
  final String id;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(name: 'product_id')
  final String productId;

  /// In the stock unit of the product. It may bring the location over the maximum of its level (a.
  /// box is not opened), but not over what fits in it.
  final String quantity;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  /// A picking location of the same warehouse.
  @JsonKey(name: 'to_location_id')
  final String toLocationId;

  Map<String, Object?> toJson() => _$ReplenishmentInputToJson(this);
}
