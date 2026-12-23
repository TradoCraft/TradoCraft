// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'registered_payment.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RegisteredPayment _$RegisteredPaymentFromJson(Map<String, dynamic> json) =>
    RegisteredPayment(
      entryDate: DateTime.parse(json['entry_date'] as String),
      entryId: json['entry_id'] as String,
      memo: json['memo'] as String,
      reference: json['reference'] as String,
      entryNumber: json['entry_number'] as String?,
    );

Map<String, dynamic> _$RegisteredPaymentToJson(RegisteredPayment instance) =>
    <String, dynamic>{
      'entry_date': instance.entryDate.toIso8601String(),
      'entry_id': instance.entryId,
      'entry_number': ?instance.entryNumber,
      'memo': instance.memo,
      'reference': instance.reference,
    };
