// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_connection_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceConnectionInput _$EinvoiceConnectionInputFromJson(
  Map<String, dynamic> json,
) => EinvoiceConnectionInput(
  providerCompanyId: json['provider_company_id'] as String,
  secretRef: json['secret_ref'] as String,
  active: json['active'] as bool?,
  autoSend: json['auto_send'] as bool?,
  testAccount: json['test_account'] as bool?,
);

Map<String, dynamic> _$EinvoiceConnectionInputToJson(
  EinvoiceConnectionInput instance,
) => <String, dynamic>{
  'active': ?instance.active,
  'auto_send': ?instance.autoSend,
  'provider_company_id': instance.providerCompanyId,
  'secret_ref': instance.secretRef,
  'test_account': ?instance.testAccount,
};
