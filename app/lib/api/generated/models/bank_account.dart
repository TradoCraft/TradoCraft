// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'bank_account.g.dart';

@JsonSerializable()
class BankAccount {
  const BankAccount({
    required this.bic,
    required this.currency,
    required this.iban,
    required this.id,
    required this.journalCode,
    required this.journalId,
    required this.journalName,
    required this.statementCount,
  });
  
  factory BankAccount.fromJson(Map<String, Object?> json) => _$BankAccountFromJson(json);
  
  final String bic;
  final String currency;

  /// Without spaces, upper case.
  final String iban;
  final String id;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  @JsonKey(name: 'journal_id')
  final String journalId;
  @JsonKey(name: 'journal_name')
  final String journalName;

  /// Statements imported for the account; while there are any, its IBAN, currency and journal.
  /// do not change and it is not deleted.
  @JsonKey(name: 'statement_count')
  final int statementCount;

  Map<String, Object?> toJson() => _$BankAccountToJson(this);
}
