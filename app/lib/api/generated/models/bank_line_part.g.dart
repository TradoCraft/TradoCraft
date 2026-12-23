// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_line_part.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankLinePart _$BankLinePartFromJson(Map<String, dynamic> json) => BankLinePart(
  amount: json['amount'] as String,
  accountId: json['account_id'] as String?,
  amountCurrency: json['amount_currency'] as String?,
  analytics: (json['analytics'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  currency: json['currency'] as String?,
  discount: json['discount'] as String?,
  label: json['label'] as String?,
  lineIds: (json['line_ids'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  partnerId: json['partner_id'] as String?,
  partnerType: json['partner_type'] as String?,
);

Map<String, dynamic> _$BankLinePartToJson(BankLinePart instance) =>
    <String, dynamic>{
      'account_id': ?instance.accountId,
      'amount': instance.amount,
      'amount_currency': ?instance.amountCurrency,
      'analytics': ?instance.analytics,
      'currency': ?instance.currency,
      'discount': ?instance.discount,
      'label': ?instance.label,
      'line_ids': ?instance.lineIds,
      'partner_id': ?instance.partnerId,
      'partner_type': ?instance.partnerType,
    };
