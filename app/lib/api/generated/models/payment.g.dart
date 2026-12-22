// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'payment.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Payment _$PaymentFromJson(Map<String, dynamic> json) => Payment(
  entryId: json['entry_id'] as String,
  entryNumber: json['entry_number'] as String?,
  reconciliation: json['reconciliation'] == null
      ? null
      : Reconciliation.fromJson(json['reconciliation'] as Map<String, dynamic>),
);

Map<String, dynamic> _$PaymentToJson(Payment instance) => <String, dynamic>{
  'entry_id': instance.entryId,
  'entry_number': ?instance.entryNumber,
  'reconciliation': ?instance.reconciliation,
};
