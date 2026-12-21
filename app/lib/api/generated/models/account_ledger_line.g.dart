// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'account_ledger_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccountLedgerLine _$AccountLedgerLineFromJson(Map<String, dynamic> json) =>
    AccountLedgerLine(
      balance: json['balance'] as String,
      credit: json['credit'] as String,
      debit: json['debit'] as String,
      entryDate: DateTime.parse(json['entry_date'] as String),
      entryId: json['entry_id'] as String,
      journalCode: json['journal_code'] as String,
      label: json['label'] as String,
      lineId: json['line_id'] as String,
      number: json['number'] as String,
      reference: json['reference'] as String,
      amountCurrency: json['amount_currency'] as String?,
      currency: json['currency'] as String?,
      partnerId: json['partner_id'] as String?,
      partnerType: json['partner_type'] as String?,
      sourceId: json['source_id'] as String?,
      sourceType: json['source_type'] as String?,
    );

Map<String, dynamic> _$AccountLedgerLineToJson(AccountLedgerLine instance) =>
    <String, dynamic>{
      'amount_currency': ?instance.amountCurrency,
      'balance': instance.balance,
      'credit': instance.credit,
      'currency': ?instance.currency,
      'debit': instance.debit,
      'entry_date': instance.entryDate.toIso8601String(),
      'entry_id': instance.entryId,
      'journal_code': instance.journalCode,
      'label': instance.label,
      'line_id': instance.lineId,
      'number': instance.number,
      'partner_id': ?instance.partnerId,
      'partner_type': ?instance.partnerType,
      'reference': instance.reference,
      'source_id': ?instance.sourceId,
      'source_type': ?instance.sourceType,
    };
