// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'line_suggestion.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LineSuggestion _$LineSuggestionFromJson(Map<String, dynamic> json) =>
    LineSuggestion(
      accountCode: json['account_code'] as String,
      accountId: json['account_id'] as String,
      amount: json['amount'] as String,
      entryDate: DateTime.parse(json['entry_date'] as String),
      entryId: json['entry_id'] as String,
      journalCode: json['journal_code'] as String,
      label: json['label'] as String,
      lineId: json['line_id'] as String,
      reference: json['reference'] as String,
      residual: json['residual'] as String,
      certain: json['certain'] as bool,
      reasons: (json['reasons'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
      amountCurrency: json['amount_currency'] as String?,
      currency: json['currency'] as String?,
      dueDate: json['due_date'] == null
          ? null
          : DateTime.parse(json['due_date'] as String),
      entryNumber: json['entry_number'] as String?,
      partnerId: json['partner_id'] as String?,
      partnerName: json['partner_name'] as String?,
      partnerType: json['partner_type'] as String?,
      residualCurrency: json['residual_currency'] as String?,
      sourceId: json['source_id'] as String?,
      sourceType: json['source_type'] as String?,
    );

Map<String, dynamic> _$LineSuggestionToJson(LineSuggestion instance) =>
    <String, dynamic>{
      'account_code': instance.accountCode,
      'account_id': instance.accountId,
      'amount': instance.amount,
      'amount_currency': ?instance.amountCurrency,
      'currency': ?instance.currency,
      'due_date': ?instance.dueDate?.toIso8601String(),
      'entry_date': instance.entryDate.toIso8601String(),
      'entry_id': instance.entryId,
      'entry_number': ?instance.entryNumber,
      'journal_code': instance.journalCode,
      'label': instance.label,
      'line_id': instance.lineId,
      'partner_id': ?instance.partnerId,
      'partner_name': ?instance.partnerName,
      'partner_type': ?instance.partnerType,
      'reference': instance.reference,
      'residual': instance.residual,
      'residual_currency': ?instance.residualCurrency,
      'source_id': ?instance.sourceId,
      'source_type': ?instance.sourceType,
      'certain': instance.certain,
      'reasons': instance.reasons,
    };
