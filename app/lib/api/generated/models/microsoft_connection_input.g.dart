// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'microsoft_connection_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MicrosoftConnectionInput _$MicrosoftConnectionInputFromJson(
  Map<String, dynamic> json,
) => MicrosoftConnectionInput(
  active: json['active'] as bool,
  clientId: json['client_id'] as String,
  secretRef: json['secret_ref'] as String,
  tenantId: json['tenant_id'] as String,
);

Map<String, dynamic> _$MicrosoftConnectionInputToJson(
  MicrosoftConnectionInput instance,
) => <String, dynamic>{
  'active': instance.active,
  'client_id': instance.clientId,
  'secret_ref': instance.secretRef,
  'tenant_id': instance.tenantId,
};
