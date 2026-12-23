// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'supplier_bank_account.g.dart';

@JsonSerializable()
class SupplierBankAccount {
  const SupplierBankAccount({
    required this.bic,
    required this.changedAt,
    required this.changedBy,
    required this.holder,
    required this.iban,
    required this.id,
    required this.supplierId,
    required this.supplierName,
    this.confirmedAt,
    this.confirmedBy,
  });
  
  factory SupplierBankAccount.fromJson(Map<String, Object?> json) => _$SupplierBankAccountFromJson(json);
  
  final String bic;
  @JsonKey(name: 'changed_at')
  final DateTime changedAt;
  @JsonKey(name: 'changed_by')
  final String changedBy;
  @JsonKey(includeIfNull: false,name: 'confirmed_at')
  final DateTime? confirmedAt;

  /// Who confirmed the account as it is now; none while it waits for confirmation and cannot.
  /// be paid.
  @JsonKey(includeIfNull: false,name: 'confirmed_by')
  final String? confirmedBy;

  /// The holder as the bank knows the account; the supplier's name when empty.
  final String holder;

  /// Without spaces, upper case.
  final String iban;
  final String id;
  @JsonKey(name: 'supplier_id')
  final String supplierId;
  @JsonKey(name: 'supplier_name')
  final String supplierName;

  Map<String, Object?> toJson() => _$SupplierBankAccountToJson(this);
}
