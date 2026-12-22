// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_other_delivery.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceOtherDelivery _$EinvoiceOtherDeliveryFromJson(
  Map<String, dynamic> json,
) => EinvoiceOtherDelivery(
  deliveredOn: DateTime.parse(json['delivered_on'] as String),
  method: json['method'] as String,
  note: json['note'] as String,
  recordedAt: DateTime.parse(json['recorded_at'] as String),
);

Map<String, dynamic> _$EinvoiceOtherDeliveryToJson(
  EinvoiceOtherDelivery instance,
) => <String, dynamic>{
  'delivered_on': instance.deliveredOn.toIso8601String(),
  'method': instance.method,
  'note': instance.note,
  'recorded_at': instance.recordedAt.toIso8601String(),
};
