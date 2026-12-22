// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_transmission.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceTransmission _$EinvoiceTransmissionFromJson(
  Map<String, dynamic> json,
) => EinvoiceTransmission(
  attempts: (json['attempts'] as num).toInt(),
  createdAt: DateTime.parse(json['created_at'] as String),
  id: json['id'] as String,
  status: json['status'] as String,
  updatedAt: DateTime.parse(json['updated_at'] as String),
  errorCode: json['error_code'] as String?,
  lastError: json['last_error'] as String?,
  nextTryAt: json['next_try_at'] == null
      ? null
      : DateTime.parse(json['next_try_at'] as String),
  providerDocumentId: json['provider_document_id'] as String?,
);

Map<String, dynamic> _$EinvoiceTransmissionToJson(
  EinvoiceTransmission instance,
) => <String, dynamic>{
  'attempts': instance.attempts,
  'created_at': instance.createdAt.toIso8601String(),
  'error_code': ?instance.errorCode,
  'id': instance.id,
  'last_error': ?instance.lastError,
  'next_try_at': ?instance.nextTryAt?.toIso8601String(),
  'provider_document_id': ?instance.providerDocumentId,
  'status': instance.status,
  'updated_at': instance.updatedAt.toIso8601String(),
};
