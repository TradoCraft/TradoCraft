// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'supplier_bank_account_input.g.dart';

@JsonSerializable()
class SupplierBankAccountInput {
  const SupplierBankAccountInput({
    required this.iban,
    this.bic,
    this.holder,
  });
  
  factory SupplierBankAccountInput.fromJson(Map<String, Object?> json) => _$SupplierBankAccountInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final String? bic;
  @JsonKey(includeIfNull: false)
  final String? holder;
  final String iban;

  Map<String, Object?> toJson() => _$SupplierBankAccountInputToJson(this);
}
