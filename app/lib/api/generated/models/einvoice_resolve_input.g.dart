// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_resolve_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceResolveInput _$EinvoiceResolveInputFromJson(
  Map<String, dynamic> json,
) => EinvoiceResolveInput(
  outcome: EinvoiceOutcome.fromJson(json['outcome'] as String),
  transmissionId: json['transmission_id'] as String,
);

Map<String, dynamic> _$EinvoiceResolveInputToJson(
  EinvoiceResolveInput instance,
) => <String, dynamic>{
  'outcome': instance.outcome,
  'transmission_id': instance.transmissionId,
};
