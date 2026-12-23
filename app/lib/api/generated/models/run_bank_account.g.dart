// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'run_bank_account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RunBankAccount _$RunBankAccountFromJson(Map<String, dynamic> json) =>
    RunBankAccount(
      iban: json['iban'] as String,
      id: json['id'] as String,
      journalCode: json['journal_code'] as String,
      journalName: json['journal_name'] as String,
    );

Map<String, dynamic> _$RunBankAccountToJson(RunBankAccount instance) =>
    <String, dynamic>{
      'iban': instance.iban,
      'id': instance.id,
      'journal_code': instance.journalCode,
      'journal_name': instance.journalName,
    };
