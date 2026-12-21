// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'line_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LineInput _$LineInputFromJson(Map<String, dynamic> json) => LineInput(
  accountId: json['account_id'] as String,
  amountCurrency: json['amount_currency'] as String?,
  analytics: (json['analytics'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  credit: json['credit'] as String?,
  currency: json['currency'] as String?,
  debit: json['debit'] as String?,
  dueDate: json['due_date'] == null
      ? null
      : DateTime.parse(json['due_date'] as String),
  label: json['label'] as String?,
  partnerId: json['partner_id'] as String?,
  partnerType: json['partner_type'] as String?,
  rate: json['rate'] as String?,
  taxCode: json['tax_code'] as String?,
  taxTags: (json['tax_tags'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
);

Map<String, dynamic> _$LineInputToJson(LineInput instance) => <String, dynamic>{
  'account_id': instance.accountId,
  'amount_currency': ?instance.amountCurrency,
  'analytics': ?instance.analytics,
  'credit': ?instance.credit,
  'currency': ?instance.currency,
  'debit': ?instance.debit,
  'due_date': ?instance.dueDate?.toIso8601String(),
  'label': ?instance.label,
  'partner_id': ?instance.partnerId,
  'partner_type': ?instance.partnerType,
  'rate': ?instance.rate,
  'tax_code': ?instance.taxCode,
  'tax_tags': ?instance.taxTags,
};
