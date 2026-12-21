// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'google_connection.g.dart';

/// The company's service account for the calendar sync.
@JsonSerializable()
class GoogleConnection {
  const GoogleConnection({
    required this.active,
    required this.clientEmail,
    required this.secretRef,
    required this.updatedAt,
    this.lastError,
    this.lastOkAt,
  });
  
  factory GoogleConnection.fromJson(Map<String, Object?> json) => _$GoogleConnectionFromJson(json);
  
  /// Off: nothing is written to Google; changes of meetings Google invited for wait.
  final bool active;

  /// The service account's address (`...@....iam.gserviceaccount.com`).
  @JsonKey(name: 'client_email')
  final String clientEmail;

  /// What went wrong in the last pass, if anything.
  @JsonKey(includeIfNull: false,name: 'last_error')
  final String? lastError;

  /// The last pass of the worker that wrote without an error.
  @JsonKey(includeIfNull: false,name: 'last_ok_at')
  final DateTime? lastOkAt;

  /// The worker reads the account's key (the JSON key file, or its PEM private key) from.
  /// `MAILBOX_SECRET_<secret_ref>`, allowed for this company by `MAILBOX_BIND_<secret_ref>`.
  @JsonKey(name: 'secret_ref')
  final String secretRef;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;

  Map<String, Object?> toJson() => _$GoogleConnectionToJson(this);
}
