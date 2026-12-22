// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_connection.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceConnection _$EinvoiceConnectionFromJson(Map<String, dynamic> json) =>
    EinvoiceConnection(
      active: json['active'] as bool,
      autoSend: json['auto_send'] as bool,
      needsTestAccount: json['needs_test_account'] as bool,
      provider: json['provider'] as String,
      providerCompanyId: json['provider_company_id'] as String,
      secretRef: json['secret_ref'] as String,
      testAccount: json['test_account'] as bool,
      checkedAt: json['checked_at'] == null
          ? null
          : DateTime.parse(json['checked_at'] as String),
      lastError: json['last_error'] as String?,
      lastOkAt: json['last_ok_at'] == null
          ? null
          : DateTime.parse(json['last_ok_at'] as String),
    );

Map<String, dynamic> _$EinvoiceConnectionToJson(EinvoiceConnection instance) =>
    <String, dynamic>{
      'active': instance.active,
      'auto_send': instance.autoSend,
      'checked_at': ?instance.checkedAt?.toIso8601String(),
      'last_error': ?instance.lastError,
      'last_ok_at': ?instance.lastOkAt?.toIso8601String(),
      'needs_test_account': instance.needsTestAccount,
      'provider': instance.provider,
      'provider_company_id': instance.providerCompanyId,
      'secret_ref': instance.secretRef,
      'test_account': instance.testAccount,
    };
