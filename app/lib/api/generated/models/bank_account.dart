// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'bank_account.g.dart';

@JsonSerializable()
class BankAccount {
  const BankAccount({
    required this.active,
    required this.currency,
    required this.iban,
    required this.id,
    required this.journalCode,
    required this.journalId,
    required this.name,
    required this.version,
    this.lastBalance,
    this.lastStatementDate,
  });
  
  factory BankAccount.fromJson(Map<String, Object?> json) => _$BankAccountFromJson(json);
  
  final bool active;
  final String currency;
  final String iban;
  final String id;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  @JsonKey(name: 'journal_id')
  final String journalId;
  @JsonKey(includeIfNull: false,name: 'last_balance')
  final String? lastBalance;

  /// The date of the last statement and its closing balance.
  @JsonKey(includeIfNull: false,name: 'last_statement_date')
  final DateTime? lastStatementDate;
  final String name;
  final int version;

  Map<String, Object?> toJson() => _$BankAccountToJson(this);
}
