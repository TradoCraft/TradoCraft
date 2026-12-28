// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'count_line.g.dart';

@JsonSerializable()
class CountLine {
  const CountLine({
    required this.id,
    required this.location,
    required this.locationId,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.recount,
    required this.round,
    required this.unit,
    this.adjustmentMoveId,
    this.countedQuantity,
    this.difference,
    this.differenceToExpected,
    this.expectedQuantity,
    this.firstQuantity,
    this.lotId,
    this.lotNumber,
    this.quantityAtPost,
  });
  
  factory CountLine.fromJson(Map<String, Object?> json) => _$CountLineFromJson(json);
  
  /// The adjustment posted for this line.
  @JsonKey(includeIfNull: false,name: 'adjustment_move_id')
  final String? adjustmentMoveId;
  @JsonKey(includeIfNull: false,name: 'counted_quantity')
  final String? countedQuantity;

  /// Counted minus the stock when the quantity was entered, without what was corrected since:.
  /// what posting corrects.
  @JsonKey(includeIfNull: false)
  final String? difference;

  /// Counted minus expected: what the count found against what the system expected when it.
  /// started. Differs from `difference` when stock moved before the line was counted.
  @JsonKey(includeIfNull: false,name: 'difference_to_expected')
  final String? differenceToExpected;

  /// What the system expected when the count was created. Left out while the count is open,.
  /// except for who has `inventory.admin`; so are the differences and the first quantity.
  @JsonKey(includeIfNull: false,name: 'expected_quantity')
  final String? expectedQuantity;

  /// What was found the first time.
  @JsonKey(includeIfNull: false,name: 'first_quantity')
  final String? firstQuantity;
  final String id;
  final String location;
  @JsonKey(name: 'location_id')
  final String locationId;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(includeIfNull: false,name: 'lot_number')
  final String? lotNumber;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  /// The stock at the moment the count was posted, before the correction.
  @JsonKey(includeIfNull: false,name: 'quantity_at_post')
  final String? quantityAtPost;

  /// The difference was too large, so this line is counted a second time.
  final bool recount;

  /// 1 for the first count of the line; goes up each time it has to be counted again.
  final int round;
  final String unit;

  Map<String, Object?> toJson() => _$CountLineToJson(this);
}
