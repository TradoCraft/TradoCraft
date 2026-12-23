// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'proposed_part.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProposedPart _$ProposedPartFromJson(Map<String, dynamic> json) => ProposedPart(
  amount: json['amount'] as String,
  documents: (json['documents'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
  lineIds: (json['line_ids'] as List<dynamic>).map((e) => e as String).toList(),
  partnerId: json['partner_id'] as String,
  partnerName: json['partner_name'] as String,
  partnerType: json['partner_type'] as String,
  amountCurrency: json['amount_currency'] as String?,
  currency: json['currency'] as String?,
);

Map<String, dynamic> _$ProposedPartToJson(ProposedPart instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'amount_currency': ?instance.amountCurrency,
      'currency': ?instance.currency,
      'documents': instance.documents,
      'line_ids': instance.lineIds,
      'partner_id': instance.partnerId,
      'partner_name': instance.partnerName,
      'partner_type': instance.partnerType,
    };
