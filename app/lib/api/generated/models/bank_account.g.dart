// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankAccount _$BankAccountFromJson(Map<String, dynamic> json) => BankAccount(
  active: json['active'] as bool,
  currency: json['currency'] as String,
  iban: json['iban'] as String,
  id: json['id'] as String,
  journalCode: json['journal_code'] as String,
  journalId: json['journal_id'] as String,
  name: json['name'] as String,
  version: (json['version'] as num).toInt(),
  lastBalance: json['last_balance'] as String?,
  lastStatementDate: json['last_statement_date'] == null
      ? null
      : DateTime.parse(json['last_statement_date'] as String),
);

Map<String, dynamic> _$BankAccountToJson(BankAccount instance) =>
    <String, dynamic>{
      'active': instance.active,
      'currency': instance.currency,
      'iban': instance.iban,
      'id': instance.id,
      'journal_code': instance.journalCode,
      'journal_id': instance.journalId,
      'last_balance': ?instance.lastBalance,
      'last_statement_date': ?instance.lastStatementDate?.toIso8601String(),
      'name': instance.name,
      'version': instance.version,
    };
