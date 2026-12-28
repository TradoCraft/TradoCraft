// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'replenishment_proposal.dart';

part 'replenishment_line.g.dart';

/// A picking location that holds less of a product than its minimum.
@JsonSerializable()
class ReplenishmentLine {
  const ReplenishmentLine({
    required this.levelId,
    required this.location,
    required this.locationId,
    required this.maxQuantity,
    required this.minQuantity,
    required this.noRoom,
    required this.onHand,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.proposals,
    required this.quantity,
    required this.tracking,
    required this.unit,
  });
  
  factory ReplenishmentLine.fromJson(Map<String, Object?> json) => _$ReplenishmentLineFromJson(json);
  
  @JsonKey(name: 'level_id')
  final String levelId;

  /// `WAREHOUSE/LOCATION`
  final String location;

  /// The picking location to fill.
  @JsonKey(name: 'location_id')
  final String locationId;
  @JsonKey(name: 'max_quantity')
  final String maxQuantity;
  @JsonKey(name: 'min_quantity')
  final String minQuantity;

  /// There is more in storage, but it does not fit in the location.
  @JsonKey(name: 'no_room')
  final bool noRoom;
  @JsonKey(name: 'on_hand')
  final String onHand;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  /// Where that comes from. Less than `quantity`, or nothing, when storage does not have it or.
  /// it does not fit.
  final List<ReplenishmentProposal> proposals;

  /// What brings it to the maximum.
  final String quantity;

  /// none | serial | lot
  final String tracking;
  final String unit;

  Map<String, Object?> toJson() => _$ReplenishmentLineToJson(this);
}
