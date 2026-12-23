// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'confirm_bank_account_input.g.dart';

@JsonSerializable()
class ConfirmBankAccountInput {
  const ConfirmBankAccountInput({
    required this.iban,
  });
  
  factory ConfirmBankAccountInput.fromJson(Map<String, Object?> json) => _$ConfirmBankAccountInputFromJson(json);
  
  /// The IBAN the confirming person saw, so a change made meanwhile is not confirmed unseen.
  final String iban;

  Map<String, Object?> toJson() => _$ConfirmBankAccountInputToJson(this);
}
