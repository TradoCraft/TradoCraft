// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'reconciled_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReconciledLine _$ReconciledLineFromJson(Map<String, dynamic> json) =>
    ReconciledLine(
      amount: json['amount'] as String,
      entryDate: DateTime.parse(json['entry_date'] as String),
      entryId: json['entry_id'] as String,
      label: json['label'] as String,
      lineId: json['line_id'] as String,
      amountCurrency: json['amount_currency'] as String?,
      currency: json['currency'] as String?,
      entryNumber: json['entry_number'] as String?,
    );

Map<String, dynamic> _$ReconciledLineToJson(ReconciledLine instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'amount_currency': ?instance.amountCurrency,
      'currency': ?instance.currency,
      'entry_date': instance.entryDate.toIso8601String(),
      'entry_id': instance.entryId,
      'entry_number': ?instance.entryNumber,
      'label': instance.label,
      'line_id': instance.lineId,
    };
