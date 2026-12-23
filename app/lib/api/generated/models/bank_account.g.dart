// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankAccount _$BankAccountFromJson(Map<String, dynamic> json) => BankAccount(
  bic: json['bic'] as String,
  currency: json['currency'] as String,
  iban: json['iban'] as String,
  id: json['id'] as String,
  journalCode: json['journal_code'] as String,
  journalId: json['journal_id'] as String,
  journalName: json['journal_name'] as String,
  statementCount: (json['statement_count'] as num).toInt(),
);

Map<String, dynamic> _$BankAccountToJson(BankAccount instance) =>
    <String, dynamic>{
      'bic': instance.bic,
      'currency': instance.currency,
      'iban': instance.iban,
      'id': instance.id,
      'journal_code': instance.journalCode,
      'journal_id': instance.journalId,
      'journal_name': instance.journalName,
      'statement_count': instance.statementCount,
    };
