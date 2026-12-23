// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'bank_line_detail.dart';
import 'bank_line_proposal.dart';

part 'bank_line.g.dart';

@JsonSerializable()
class BankLine {
  const BankLine({
    required this.amount,
    required this.bankReference,
    required this.bookingDate,
    required this.communication,
    required this.counterpartyAccount,
    required this.counterpartyName,
    required this.details,
    required this.id,
    required this.position,
    required this.reference,
    required this.status,
    this.duplicateDate,
    this.entryId,
    this.entryNumber,
    this.possibleDuplicateDate,
    this.possibleDuplicateOf,
    this.proposal,
    this.valueDate,
  });
  
  factory BankLine.fromJson(Map<String, Object?> json) => _$BankLineFromJson(json);
  
  /// Positive for money received.
  final String amount;
  @JsonKey(name: 'bank_reference')
  final String bankReference;
  @JsonKey(name: 'booking_date')
  final DateTime bookingDate;
  final String communication;
  @JsonKey(name: 'counterparty_account')
  final String counterpartyAccount;
  @JsonKey(name: 'counterparty_name')
  final String counterpartyName;
  final List<BankLineDetail> details;

  /// The date of that other statement.
  @JsonKey(includeIfNull: false,name: 'duplicate_date')
  final DateTime? duplicateDate;
  @JsonKey(includeIfNull: false,name: 'entry_id')
  final String? entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  final String id;
  final int position;

  /// For an open movement: it may be on the statement of this date too, but there are more.
  /// payments of this day and amount than there. Book it, or say that it is the same.
  @JsonKey(includeIfNull: false,name: 'possible_duplicate_date')
  final DateTime? possibleDuplicateDate;

  /// The movement it may be, to send when it is the same.
  @JsonKey(includeIfNull: false,name: 'possible_duplicate_of')
  final String? possibleDuplicateOf;
  @JsonKey(includeIfNull: false)
  final BankLineProposal? proposal;
  final String reference;

  /// open | booked | linked | duplicate (it is on another statement too) | none (a movement of.
  /// nothing).
  final String status;
  @JsonKey(includeIfNull: false,name: 'value_date')
  final DateTime? valueDate;

  Map<String, Object?> toJson() => _$BankLineToJson(this);
}
