// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_connection.g.dart';

/// The company's account at the access point.
@JsonSerializable()
class EinvoiceConnection {
  const EinvoiceConnection({
    required this.active,
    required this.autoSend,
    required this.needsTestAccount,
    required this.provider,
    required this.providerCompanyId,
    required this.secretRef,
    required this.testAccount,
    this.checkedAt,
    this.lastError,
    this.lastOkAt,
  });
  
  factory EinvoiceConnection.fromJson(Map<String, Object?> json) => _$EinvoiceConnectionFromJson(json);
  
  final bool active;

  /// Sends an invoice as soon as it is posted.
  @JsonKey(name: 'auto_send')
  final bool autoSend;

  /// When the worker last looked at the account; null after a change.
  @JsonKey(includeIfNull: false,name: 'checked_at')
  final DateTime? checkedAt;
  @JsonKey(includeIfNull: false,name: 'last_error')
  final String? lastError;
  @JsonKey(includeIfNull: false,name: 'last_ok_at')
  final DateTime? lastOkAt;

  /// Whether this environment only takes a test account.
  @JsonKey(name: 'needs_test_account')
  final bool needsTestAccount;

  /// `recommand`.
  final String provider;

  /// The provider's own id of the company. Empty: there is no connection yet.
  @JsonKey(name: 'provider_company_id')
  final String providerCompanyId;

  /// Names the worker variables `EINVOICE_SECRET_<ref>` (`<key>:<secret>`) and.
  /// `EINVOICE_BIND_<ref>` (`<company id>:<server>`). The secret itself is not stored.
  @JsonKey(name: 'secret_ref')
  final String secretRef;

  /// A test account of the provider: the only kind that is used outside a live environment.
  @JsonKey(name: 'test_account')
  final bool testAccount;

  Map<String, Object?> toJson() => _$EinvoiceConnectionToJson(this);
}
