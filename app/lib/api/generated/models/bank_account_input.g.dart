// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_account_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankAccountInput _$BankAccountInputFromJson(Map<String, dynamic> json) =>
    BankAccountInput(
      iban: json['iban'] as String,
      journalId: json['journal_id'] as String,
      bic: json['bic'] as String?,
      currency: json['currency'] as String?,
    );

Map<String, dynamic> _$BankAccountInputToJson(BankAccountInput instance) =>
    <String, dynamic>{
      'bic': ?instance.bic,
      'currency': ?instance.currency,
      'iban': instance.iban,
      'journal_id': instance.journalId,
    };
