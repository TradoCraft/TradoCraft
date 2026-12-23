// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'bank_account_input.g.dart';

@JsonSerializable()
class BankAccountInput {
  const BankAccountInput({
    required this.iban,
    required this.journalId,
    this.bic,
    this.currency,
  });
  
  factory BankAccountInput.fromJson(Map<String, Object?> json) => _$BankAccountInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final String? bic;

  /// The account's currency; the company's when left out.
  @JsonKey(includeIfNull: false)
  final String? currency;
  final String iban;

  /// A bank journal with a default account, which no other bank account has.
  @JsonKey(name: 'journal_id')
  final String journalId;

  Map<String, Object?> toJson() => _$BankAccountInputToJson(this);
}
