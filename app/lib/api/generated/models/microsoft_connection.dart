// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'microsoft_connection.g.dart';

/// The company's Entra application for the calendar sync.
@JsonSerializable()
class MicrosoftConnection {
  const MicrosoftConnection({
    required this.active,
    required this.clientId,
    required this.secretRef,
    required this.tenantId,
    required this.updatedAt,
    this.lastError,
    this.lastOkAt,
  });
  
  factory MicrosoftConnection.fromJson(Map<String, Object?> json) => _$MicrosoftConnectionFromJson(json);
  
  /// Off: nothing is written to Microsoft 365, and meetings get iCalendar mail again.
  final bool active;

  /// Application (client) id.
  @JsonKey(name: 'client_id')
  final String clientId;

  /// What went wrong in the last pass, if anything.
  @JsonKey(includeIfNull: false,name: 'last_error')
  final String? lastError;

  /// The last pass of the worker that wrote without an error.
  @JsonKey(includeIfNull: false,name: 'last_ok_at')
  final DateTime? lastOkAt;

  /// The worker reads the client secret from `MAILBOX_SECRET_<secret_ref>`, allowed for this.
  /// company by `MAILBOX_BIND_<secret_ref>`, as for a helpdesk mailbox.
  @JsonKey(name: 'secret_ref')
  final String secretRef;

  /// Directory (tenant) id or its primary domain.
  @JsonKey(name: 'tenant_id')
  final String tenantId;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;

  Map<String, Object?> toJson() => _$MicrosoftConnectionToJson(this);
}
