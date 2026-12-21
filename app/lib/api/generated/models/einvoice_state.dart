// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'einvoice_problem.dart';
import 'einvoice_scope.dart';

part 'einvoice_state.g.dart';

/// A document as an electronic invoice: whether it gets one and what is still wrong.
@JsonSerializable()
class EinvoiceState {
  const EinvoiceState({
    required this.blocksPosting,
    required this.problems,
    required this.scope,
    this.recipientId,
    this.writtenAt,
  });
  
  factory EinvoiceState.fromJson(Map<String, Object?> json) => _$EinvoiceStateFromJson(json);
  
  /// Posting is refused until the problems are gone.
  @JsonKey(name: 'blocks_posting')
  final bool blocksPosting;

  /// Empty: the XML can be made.
  final List<EinvoiceProblem> problems;

  /// The customer's Peppol address in use.
  @JsonKey(includeIfNull: false,name: 'recipient_id')
  final String? recipientId;
  final EinvoiceScope scope;

  /// When the stored XML was written; null when there is none yet.
  @JsonKey(includeIfNull: false,name: 'written_at')
  final DateTime? writtenAt;

  Map<String, Object?> toJson() => _$EinvoiceStateToJson(this);
}
