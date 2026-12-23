// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'statement_line.g.dart';

@JsonSerializable()
class StatementLine {
  const StatementLine({
    required this.amount,
    required this.bankReference,
    required this.batchReference,
    required this.bookingDate,
    required this.communication,
    required this.counterpartyAccount,
    required this.counterpartyName,
    required this.id,
    required this.linked,
    required this.seq,
    required this.statementId,
    required this.structuredReference,
    this.entryId,
    this.entryNumber,
    this.valueDate,
  });
  
  factory StatementLine.fromJson(Map<String, Object?> json) => _$StatementLineFromJson(json);
  
  /// Positive is money in.
  final String amount;
  @JsonKey(name: 'bank_reference')
  final String bankReference;

  /// The payment information id of a batch booked as one amount, such as a payment run.
  @JsonKey(name: 'batch_reference')
  final String batchReference;
  @JsonKey(name: 'booking_date')
  final DateTime bookingDate;
  final String communication;
  @JsonKey(name: 'counterparty_account')
  final String counterpartyAccount;
  @JsonKey(name: 'counterparty_name')
  final String counterpartyName;

  /// The entry that books the movement; none while it is open.
  @JsonKey(includeIfNull: false,name: 'entry_id')
  final String? entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  final String id;

  /// The entry is a payment registered by hand that the movement was linked to.
  final bool linked;
  final int seq;
  @JsonKey(name: 'statement_id')
  final String statementId;
  @JsonKey(name: 'structured_reference')
  final String structuredReference;
  @JsonKey(includeIfNull: false,name: 'value_date')
  final DateTime? valueDate;

  Map<String, Object?> toJson() => _$StatementLineToJson(this);
}
