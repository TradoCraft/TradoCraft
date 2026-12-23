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
    this.active,
    this.currency,
    this.name,
    this.version,
  });
  
  factory BankAccountInput.fromJson(Map<String, Object?> json) => _$BankAccountInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;

  /// The company currency when left out. Fixed once the account has statements.
  @JsonKey(includeIfNull: false)
  final String? currency;

  /// Fixed once the account has statements.
  final String iban;

  /// A bank journal with a default account; one per bank account.
  @JsonKey(name: 'journal_id')
  final String journalId;
  @JsonKey(includeIfNull: false)
  final String? name;

  /// The version that was read, for `PUT`.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$BankAccountInputToJson(this);
}
