// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'belgian_vat_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BelgianVatLine _$BelgianVatLineFromJson(Map<String, dynamic> json) =>
    BelgianVatLine(
      amount: json['amount'] as String,
      entryDate: DateTime.parse(json['entry_date'] as String),
      entryId: json['entry_id'] as String,
      memo: json['memo'] as String,
      number: json['number'] as String,
      reference: json['reference'] as String,
    );

Map<String, dynamic> _$BelgianVatLineToJson(BelgianVatLine instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'entry_date': instance.entryDate.toIso8601String(),
      'entry_id': instance.entryId,
      'memo': instance.memo,
      'number': instance.number,
      'reference': instance.reference,
    };
