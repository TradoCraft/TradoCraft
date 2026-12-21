// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'journal_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

JournalLine _$JournalLineFromJson(Map<String, dynamic> json) => JournalLine(
  accountCode: json['account_code'] as String,
  accountId: json['account_id'] as String,
  accountName: json['account_name'] as String,
  analytics: (json['analytics'] as List<dynamic>)
      .map((e) => LineAnalytic.fromJson(e as Map<String, dynamic>))
      .toList(),
  credit: json['credit'] as String,
  debit: json['debit'] as String,
  id: json['id'] as String,
  label: json['label'] as String,
  lineNo: (json['line_no'] as num).toInt(),
  taxTags: (json['tax_tags'] as List<dynamic>).map((e) => e as String).toList(),
  amountCurrency: json['amount_currency'] as String?,
  currency: json['currency'] as String?,
  dueDate: json['due_date'] == null
      ? null
      : DateTime.parse(json['due_date'] as String),
  partnerId: json['partner_id'] as String?,
  partnerType: json['partner_type'] as String?,
  rate: json['rate'] as String?,
  taxCode: json['tax_code'] as String?,
);

Map<String, dynamic> _$JournalLineToJson(JournalLine instance) =>
    <String, dynamic>{
      'account_code': instance.accountCode,
      'account_id': instance.accountId,
      'account_name': instance.accountName,
      'amount_currency': ?instance.amountCurrency,
      'analytics': instance.analytics,
      'credit': instance.credit,
      'currency': ?instance.currency,
      'debit': instance.debit,
      'due_date': ?instance.dueDate?.toIso8601String(),
      'id': instance.id,
      'label': instance.label,
      'line_no': instance.lineNo,
      'partner_id': ?instance.partnerId,
      'partner_type': ?instance.partnerType,
      'rate': ?instance.rate,
      'tax_code': ?instance.taxCode,
      'tax_tags': instance.taxTags,
    };
