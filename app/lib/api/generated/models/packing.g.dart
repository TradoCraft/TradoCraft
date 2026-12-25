// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'packing.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Packing _$PackingFromJson(Map<String, dynamic> json) => Packing(
  carrier: json['carrier'] as String,
  complete: json['complete'] as bool,
  customerName: json['customer_name'] as String,
  deliveryNoteId: json['delivery_note_id'] as String,
  deliveryNoteNumber: json['delivery_note_number'] as String,
  lines: (json['lines'] as List<dynamic>)
      .map((e) => PackingLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  packages: (json['packages'] as List<dynamic>)
      .map((e) => DeliveryPackage.fromJson(e as Map<String, dynamic>))
      .toList(),
  status: json['status'] as String,
  trackingNumber: json['tracking_number'] as String,
);

Map<String, dynamic> _$PackingToJson(Packing instance) => <String, dynamic>{
  'carrier': instance.carrier,
  'complete': instance.complete,
  'customer_name': instance.customerName,
  'delivery_note_id': instance.deliveryNoteId,
  'delivery_note_number': instance.deliveryNoteNumber,
  'lines': instance.lines,
  'packages': instance.packages,
  'status': instance.status,
  'tracking_number': instance.trackingNumber,
};
