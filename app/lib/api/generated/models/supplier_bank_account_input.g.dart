// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'supplier_bank_account_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SupplierBankAccountInput _$SupplierBankAccountInputFromJson(
  Map<String, dynamic> json,
) => SupplierBankAccountInput(
  iban: json['iban'] as String,
  bic: json['bic'] as String?,
  holder: json['holder'] as String?,
);

Map<String, dynamic> _$SupplierBankAccountInputToJson(
  SupplierBankAccountInput instance,
) => <String, dynamic>{
  'bic': ?instance.bic,
  'holder': ?instance.holder,
  'iban': instance.iban,
};
