// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_event.g.dart';

/// One step in the history of an electronic invoice.
@JsonSerializable()
class EinvoiceEvent {
  const EinvoiceEvent({
    required this.createdAt,
    required this.message,
    required this.status,
    this.userName,
  });
  
  factory EinvoiceEvent.fromJson(Map<String, Object?> json) => _$EinvoiceEventFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  final String message;
  final String status;

  /// Who did it; null for the worker.
  @JsonKey(includeIfNull: false,name: 'user_name')
  final String? userName;

  Map<String, Object?> toJson() => _$EinvoiceEventToJson(this);
}
