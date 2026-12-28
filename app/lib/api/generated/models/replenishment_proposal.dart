// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'replenishment_unit.dart';

part 'replenishment_proposal.g.dart';

/// Goods to take from one storage location.
@JsonSerializable()
class ReplenishmentProposal {
  const ReplenishmentProposal({
    required this.location,
    required this.locationId,
    required this.quantity,
    required this.serialUnits,
    this.expiryDate,
    this.lotId,
    this.lotNumber,
  });
  
  factory ReplenishmentProposal.fromJson(Map<String, Object?> json) => _$ReplenishmentProposalFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'expiry_date')
  final DateTime? expiryDate;

  /// `WAREHOUSE/LOCATION`
  final String location;
  @JsonKey(name: 'location_id')
  final String locationId;
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;
  @JsonKey(includeIfNull: false,name: 'lot_number')
  final String? lotNumber;
  final String quantity;

  /// The units that stand there, of a product with serial numbers; any of them will do.
  @JsonKey(name: 'serial_units')
  final List<ReplenishmentUnit> serialUnits;

  Map<String, Object?> toJson() => _$ReplenishmentProposalToJson(this);
}
