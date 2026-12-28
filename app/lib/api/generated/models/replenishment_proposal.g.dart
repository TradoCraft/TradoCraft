// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'replenishment_proposal.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReplenishmentProposal _$ReplenishmentProposalFromJson(
  Map<String, dynamic> json,
) => ReplenishmentProposal(
  location: json['location'] as String,
  locationId: json['location_id'] as String,
  quantity: json['quantity'] as String,
  serialUnits: (json['serial_units'] as List<dynamic>)
      .map((e) => ReplenishmentUnit.fromJson(e as Map<String, dynamic>))
      .toList(),
  expiryDate: json['expiry_date'] == null
      ? null
      : DateTime.parse(json['expiry_date'] as String),
  lotId: json['lot_id'] as String?,
  lotNumber: json['lot_number'] as String?,
);

Map<String, dynamic> _$ReplenishmentProposalToJson(
  ReplenishmentProposal instance,
) => <String, dynamic>{
  'expiry_date': ?instance.expiryDate?.toIso8601String(),
  'location': instance.location,
  'location_id': instance.locationId,
  'lot_id': ?instance.lotId,
  'lot_number': ?instance.lotNumber,
  'quantity': instance.quantity,
  'serial_units': instance.serialUnits,
};
