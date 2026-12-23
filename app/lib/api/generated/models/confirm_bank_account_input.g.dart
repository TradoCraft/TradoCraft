// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'confirm_bank_account_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ConfirmBankAccountInput _$ConfirmBankAccountInputFromJson(
  Map<String, dynamic> json,
) => ConfirmBankAccountInput(
  iban: json['iban'] as String,
  bic: json['bic'] as String?,
  holder: json['holder'] as String?,
);

Map<String, dynamic> _$ConfirmBankAccountInputToJson(
  ConfirmBankAccountInput instance,
) => <String, dynamic>{
  'bic': ?instance.bic,
  'holder': ?instance.holder,
  'iban': instance.iban,
};
