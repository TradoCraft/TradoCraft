// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'aged_item.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AgedItem _$AgedItemFromJson(Map<String, dynamic> json) => AgedItem(
  accountId: json['account_id'] as String,
  amount: json['amount'] as String,
  dueDate: DateTime.parse(json['due_date'] as String),
  entryDate: DateTime.parse(json['entry_date'] as String),
  entryId: json['entry_id'] as String,
  label: json['label'] as String,
  lineId: json['line_id'] as String,
  open: json['open'] as String,
  reference: json['reference'] as String,
  revaluation: json['revaluation'] as bool,
  amountCurrency: json['amount_currency'] as String?,
  currency: json['currency'] as String?,
  entryNumber: json['entry_number'] as String?,
  openCurrency: json['open_currency'] as String?,
  partnerId: json['partner_id'] as String?,
  partnerType: json['partner_type'] as String?,
  sourceId: json['source_id'] as String?,
  sourceType: json['source_type'] as String?,
);

Map<String, dynamic> _$AgedItemToJson(AgedItem instance) => <String, dynamic>{
  'account_id': instance.accountId,
  'amount': instance.amount,
  'amount_currency': ?instance.amountCurrency,
  'currency': ?instance.currency,
  'due_date': instance.dueDate.toIso8601String(),
  'entry_date': instance.entryDate.toIso8601String(),
  'entry_id': instance.entryId,
  'entry_number': ?instance.entryNumber,
  'label': instance.label,
  'line_id': instance.lineId,
  'open': instance.open,
  'open_currency': ?instance.openCurrency,
  'partner_id': ?instance.partnerId,
  'partner_type': ?instance.partnerType,
  'reference': instance.reference,
  'revaluation': instance.revaluation,
  'source_id': ?instance.sourceId,
  'source_type': ?instance.sourceType,
};
