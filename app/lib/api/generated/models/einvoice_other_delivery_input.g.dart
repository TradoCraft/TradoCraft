// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_other_delivery_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceOtherDeliveryInput _$EinvoiceOtherDeliveryInputFromJson(
  Map<String, dynamic> json,
) => EinvoiceOtherDeliveryInput(
  deliveredOn: DateTime.parse(json['delivered_on'] as String),
  method: json['method'] as String,
  note: json['note'] as String?,
);

Map<String, dynamic> _$EinvoiceOtherDeliveryInputToJson(
  EinvoiceOtherDeliveryInput instance,
) => <String, dynamic>{
  'delivered_on': instance.deliveredOn.toIso8601String(),
  'method': instance.method,
  'note': ?instance.note,
};
