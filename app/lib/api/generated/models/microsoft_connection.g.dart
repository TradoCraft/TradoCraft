// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'microsoft_connection.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MicrosoftConnection _$MicrosoftConnectionFromJson(Map<String, dynamic> json) =>
    MicrosoftConnection(
      active: json['active'] as bool,
      clientId: json['client_id'] as String,
      secretRef: json['secret_ref'] as String,
      tenantId: json['tenant_id'] as String,
      updatedAt: DateTime.parse(json['updated_at'] as String),
      lastError: json['last_error'] as String?,
      lastOkAt: json['last_ok_at'] == null
          ? null
          : DateTime.parse(json['last_ok_at'] as String),
    );

Map<String, dynamic> _$MicrosoftConnectionToJson(
  MicrosoftConnection instance,
) => <String, dynamic>{
  'active': instance.active,
  'client_id': instance.clientId,
  'last_error': ?instance.lastError,
  'last_ok_at': ?instance.lastOkAt?.toIso8601String(),
  'secret_ref': instance.secretRef,
  'tenant_id': instance.tenantId,
  'updated_at': instance.updatedAt.toIso8601String(),
};
