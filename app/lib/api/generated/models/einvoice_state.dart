// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'einvoice_event.dart';
import 'einvoice_other_delivery.dart';
import 'einvoice_problem.dart';
import 'einvoice_scope.dart';
import 'einvoice_transmission.dart';

part 'einvoice_state.g.dart';

/// A document as an electronic invoice: whether it gets one and what is still wrong.
@JsonSerializable()
class EinvoiceState {
  const EinvoiceState({
    required this.blocksPosting,
    required this.canSend,
    required this.connected,
    required this.history,
    required this.problems,
    required this.scope,
    this.otherDelivery,
    this.recipientId,
    this.transmission,
    this.writtenAt,
  });
  
  factory EinvoiceState.fromJson(Map<String, Object?> json) => _$EinvoiceStateFromJson(json);
  
  /// Posting is refused until the problems are gone.
  @JsonKey(name: 'blocks_posting')
  final bool blocksPosting;

  /// Whether `POST /customer-invoices/{id}/einvoice/send` would take it now.
  @JsonKey(name: 'can_send')
  final bool canSend;

  /// Whether the company has an active connection to a Peppol access point.
  final bool connected;

  /// Everything that happened while it was sent, oldest first.
  final List<EinvoiceEvent> history;

  /// How the customer got it without Peppol.
  @JsonKey(includeIfNull: false,name: 'other_delivery')
  final EinvoiceOtherDelivery? otherDelivery;

  /// Empty: the XML can be made.
  final List<EinvoiceProblem> problems;

  /// The customer's Peppol address in use.
  @JsonKey(includeIfNull: false,name: 'recipient_id')
  final String? recipientId;
  final EinvoiceScope scope;

  /// The latest time it was sent.
  @JsonKey(includeIfNull: false)
  final EinvoiceTransmission? transmission;

  /// When the stored XML was written; null when there is none yet.
  @JsonKey(includeIfNull: false,name: 'written_at')
  final DateTime? writtenAt;

  Map<String, Object?> toJson() => _$EinvoiceStateToJson(this);
}
