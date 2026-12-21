// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'inbound_result.g.dart';

@JsonSerializable()
class InboundResult {
  const InboundResult({
    required this.calendarReply,
    required this.duplicate,
    required this.newTicket,
    this.ticketId,
    this.ticketNumber,
  });
  
  factory InboundResult.fromJson(Map<String, Object?> json) => _$InboundResultFromJson(json);
  
  /// The mail answered a meeting invitation: no ticket. An imported file's answer is not.
  /// recorded either; answers count only from mail fetched from the mail server.
  @JsonKey(name: 'calendar_reply')
  final bool calendarReply;
  final bool duplicate;
  @JsonKey(name: 'new_ticket')
  final bool newTicket;

  /// Absent when the mail was an answer to a meeting invitation (`calendar_reply`).
  @JsonKey(includeIfNull: false,name: 'ticket_id')
  final String? ticketId;
  @JsonKey(includeIfNull: false,name: 'ticket_number')
  final String? ticketNumber;

  Map<String, Object?> toJson() => _$InboundResultToJson(this);
}
