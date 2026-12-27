// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'put_away_input.g.dart';

@JsonSerializable()
class PutAwayInput {
  const PutAwayInput({
    required this.fromLocationId,
    required this.id,
    required this.productId,
    required this.quantity,
    required this.toLocationId,
    this.lotId,
    this.serialUnitId,
  });
  
  factory PutAwayInput.fromJson(Map<String, Object?> json) => _$PutAwayInputFromJson(json);
  
  /// The receiving location the goods stand in.
  @JsonKey(name: 'from_location_id')
  final String fromLocationId;

  /// Chosen by the client; a retry with the same id changes nothing.
  final String id;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(name: 'product_id')
  final String productId;

  /// In the stock unit of the product.
  final String quantity;
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  /// Where they go: any storage, picking or quarantine location of the same warehouse, also.
  /// another one than was proposed.
  @JsonKey(name: 'to_location_id')
  final String toLocationId;

  Map<String, Object?> toJson() => _$PutAwayInputToJson(this);
}
