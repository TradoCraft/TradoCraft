// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'payment_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PaymentInput _$PaymentInputFromJson(Map<String, dynamic> json) => PaymentInput(
  amount: json['amount'] as String,
  date: DateTime.parse(json['date'] as String),
  journalId: json['journal_id'] as String,
  partnerId: json['partner_id'] as String,
  partnerType: json['partner_type'] as String,
  currency: json['currency'] as String?,
  discount: json['discount'] as String?,
  lineIds: (json['line_ids'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  reference: json['reference'] as String?,
);

Map<String, dynamic> _$PaymentInputToJson(PaymentInput instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'currency': ?instance.currency,
      'date': instance.date.toIso8601String(),
      'discount': ?instance.discount,
      'journal_id': instance.journalId,
      'line_ids': ?instance.lineIds,
      'partner_id': instance.partnerId,
      'partner_type': instance.partnerType,
      'reference': ?instance.reference,
    };
