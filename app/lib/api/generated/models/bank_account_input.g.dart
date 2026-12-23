// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_account_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankAccountInput _$BankAccountInputFromJson(Map<String, dynamic> json) =>
    BankAccountInput(
      iban: json['iban'] as String,
      journalId: json['journal_id'] as String,
      active: json['active'] as bool?,
      currency: json['currency'] as String?,
      name: json['name'] as String?,
      version: (json['version'] as num?)?.toInt(),
    );

Map<String, dynamic> _$BankAccountInputToJson(BankAccountInput instance) =>
    <String, dynamic>{
      'active': ?instance.active,
      'currency': ?instance.currency,
      'iban': instance.iban,
      'journal_id': instance.journalId,
      'name': ?instance.name,
      'version': ?instance.version,
    };
