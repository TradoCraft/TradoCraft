// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'run_bank_account.g.dart';

/// A bank account a run can pay from.
@JsonSerializable()
class RunBankAccount {
  const RunBankAccount({
    required this.iban,
    required this.id,
    required this.journalCode,
    required this.journalName,
  });
  
  factory RunBankAccount.fromJson(Map<String, Object?> json) => _$RunBankAccountFromJson(json);
  
  final String iban;
  final String id;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  @JsonKey(name: 'journal_name')
  final String journalName;

  Map<String, Object?> toJson() => _$RunBankAccountToJson(this);
}
