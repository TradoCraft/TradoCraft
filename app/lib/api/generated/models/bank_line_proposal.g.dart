// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_line_proposal.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankLineProposal _$BankLineProposalFromJson(Map<String, dynamic> json) =>
    BankLineProposal(
      confidence: json['confidence'] as String,
      parts: (json['parts'] as List<dynamic>)
          .map((e) => ProposedPart.fromJson(e as Map<String, dynamic>))
          .toList(),
      reason: json['reason'] as String,
      entryNumber: json['entry_number'] as String?,
      ledgerLineId: json['ledger_line_id'] as String?,
      paymentRun: json['payment_run'] == null
          ? null
          : ProposedRun.fromJson(json['payment_run'] as Map<String, dynamic>),
    );

Map<String, dynamic> _$BankLineProposalToJson(BankLineProposal instance) =>
    <String, dynamic>{
      'confidence': instance.confidence,
      'entry_number': ?instance.entryNumber,
      'ledger_line_id': ?instance.ledgerLineId,
      'parts': instance.parts,
      'payment_run': ?instance.paymentRun,
      'reason': instance.reason,
    };
