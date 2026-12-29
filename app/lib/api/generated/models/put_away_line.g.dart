// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'put_away_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PutAwayLine _$PutAwayLineFromJson(Map<String, dynamic> json) => PutAwayLine(
  location: json['location'] as String,
  locationId: json['location_id'] as String,
  productCode: json['product_code'] as String,
  productId: json['product_id'] as String,
  productName: json['product_name'] as String,
  proposals: (json['proposals'] as List<dynamic>)
      .map((e) => PutAwayProposal.fromJson(e as Map<String, dynamic>))
      .toList(),
  quantity: json['quantity'] as String,
  reserved: json['reserved'] as String,
  serialUnits: (json['serial_units'] as List<dynamic>)
      .map((e) => PutAwayUnit.fromJson(e as Map<String, dynamic>))
      .toList(),
  tracking: json['tracking'] as String,
  unit: json['unit'] as String,
  lotId: json['lot_id'] as String?,
  lotNumber: json['lot_number'] as String?,
  lotStatus: json['lot_status'] as String?,
);

Map<String, dynamic> _$PutAwayLineToJson(PutAwayLine instance) =>
    <String, dynamic>{
      'location': instance.location,
      'location_id': instance.locationId,
      'lot_id': ?instance.lotId,
      'lot_number': ?instance.lotNumber,
      'lot_status': ?instance.lotStatus,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'proposals': instance.proposals,
      'quantity': instance.quantity,
      'reserved': instance.reserved,
      'serial_units': instance.serialUnits,
      'tracking': instance.tracking,
      'unit': instance.unit,
    };
