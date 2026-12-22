// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_transmission.g.dart';

/// The latest time an invoice was handed over.
@JsonSerializable()
class EinvoiceTransmission {
  const EinvoiceTransmission({
    required this.attempts,
    required this.createdAt,
    required this.id,
    required this.status,
    required this.updatedAt,
    this.errorCode,
    this.lastError,
    this.nextTryAt,
    this.providerDocumentId,
  });
  
  factory EinvoiceTransmission.fromJson(Map<String, Object?> json) => _$EinvoiceTransmissionFromJson(json);
  
  /// How often the worker took it up, also to ask how far it is.
  final int attempts;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;

  /// Why it failed: `recipient_not_found`, `document_not_supported`, `validation`, …
  @JsonKey(includeIfNull: false,name: 'error_code')
  final String? errorCode;
  final String id;
  @JsonKey(includeIfNull: false,name: 'last_error')
  final String? lastError;

  /// When the worker takes it up again; null when it is finished or waits for a person.
  @JsonKey(includeIfNull: false,name: 'next_try_at')
  final DateTime? nextTryAt;
  @JsonKey(includeIfNull: false,name: 'provider_document_id')
  final String? providerDocumentId;

  /// `queued`, `sending`, `accepted` (the provider has it), `delivered` (the customer's access.
  /// point has it), `rejected` (it did not arrive), `failed` (it was not sent) or `unknown`.
  final String status;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;

  Map<String, Object?> toJson() => _$EinvoiceTransmissionToJson(this);
}
