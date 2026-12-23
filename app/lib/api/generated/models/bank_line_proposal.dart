// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'proposed_part.dart';
import 'proposed_run.dart';

part 'bank_line_proposal.g.dart';

@JsonSerializable()
class BankLineProposal {
  const BankLineProposal({
    required this.confidence,
    required this.parts,
    required this.reason,
    this.entryNumber,
    this.ledgerLineId,
    this.paymentRun,
  });
  
  factory BankLineProposal.fromJson(Map<String, Object?> json) => _$BankLineProposalFromJson(json);
  
  /// certain | likely
  final String confidence;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;

  /// The line to link, for a payment that was registered before.
  @JsonKey(includeIfNull: false,name: 'ledger_line_id')
  final String? ledgerLineId;

  /// What to book; empty for a payment that was registered before.
  final List<ProposedPart> parts;

  /// The payment run the movement executes: the bank paid its file as one amount. Book it with.
  /// `payment_run_id`; the run books its transfers.
  @JsonKey(includeIfNull: false,name: 'payment_run')
  final ProposedRun? paymentRun;

  /// reference | batch | registered | invoice_number | known_account | payment_run
  final String reason;

  Map<String, Object?> toJson() => _$BankLineProposalToJson(this);
}
