// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'transfer_arrival.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

TransferArrival _$TransferArrivalFromJson(Map<String, dynamic> json) =>
    TransferArrival(
      id: json['id'] as String,
      lineId: json['line_id'] as String,
      locationId: json['location_id'] as String,
      quantity: json['quantity'] as String,
    );

Map<String, dynamic> _$TransferArrivalToJson(TransferArrival instance) =>
    <String, dynamic>{
      'id': instance.id,
      'line_id': instance.lineId,
      'location_id': instance.locationId,
      'quantity': instance.quantity,
    };
