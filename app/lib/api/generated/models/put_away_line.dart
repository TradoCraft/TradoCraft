// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'put_away_proposal.dart';
import 'put_away_unit.dart';

part 'put_away_line.g.dart';

/// Goods that stand in a receiving location.
@JsonSerializable()
class PutAwayLine {
  const PutAwayLine({
    required this.location,
    required this.locationId,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.proposals,
    required this.quantity,
    required this.reserved,
    required this.serialUnits,
    required this.tracking,
    required this.unit,
    this.lotId,
    this.lotNumber,
    this.lotStatus,
  });
  
  factory PutAwayLine.fromJson(Map<String, Object?> json) => _$PutAwayLineFromJson(json);
  
  /// Where the goods stand, `WAREHOUSE/LOCATION`.
  final String location;
  @JsonKey(name: 'location_id')
  final String locationId;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(includeIfNull: false,name: 'lot_number')
  final String? lotNumber;

  /// available | quarantine | blocked; empty without a lot.
  @JsonKey(includeIfNull: false,name: 'lot_status')
  final String? lotStatus;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  /// Where it goes. Less than `quantity`, or nothing, when no rule names a place with room.
  final List<PutAwayProposal> proposals;

  /// What can be put away: on hand without what is reserved.
  final String quantity;

  /// Reserved for orders: it stays where it is and is picked from there.
  final String reserved;

  /// The units that stand there, of a product with serial numbers.
  @JsonKey(name: 'serial_units')
  final List<PutAwayUnit> serialUnits;

  /// none | serial | lot
  final String tracking;
  final String unit;

  Map<String, Object?> toJson() => _$PutAwayLineToJson(this);
}
