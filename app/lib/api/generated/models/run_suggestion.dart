// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'run_suggestion.g.dart';

/// A payment run a movement may have paid.
@JsonSerializable()
class RunSuggestion {
  const RunSuggestion({
    required this.bankAccountId,
    required this.bankIban,
    required this.createdAt,
    required this.createdBy,
    required this.dueBy,
    required this.executionDate,
    required this.id,
    required this.journalCode,
    required this.journalId,
    required this.number,
    required this.paymentCount,
    required this.status,
    required this.total,
    required this.certain,
    this.approvedAt,
    this.approvedBy,
    this.entryId,
    this.entryNumber,
    this.executedAt,
    this.exportedAt,
  });
  
  factory RunSuggestion.fromJson(Map<String, Object?> json) => _$RunSuggestionFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'approved_at')
  final DateTime? approvedAt;
  @JsonKey(includeIfNull: false,name: 'approved_by')
  final String? approvedBy;
  @JsonKey(name: 'bank_account_id')
  final String bankAccountId;
  @JsonKey(name: 'bank_iban')
  final String bankIban;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'created_by')
  final String createdBy;
  @JsonKey(name: 'due_by')
  final DateTime dueBy;

  /// The entry that booked the payments.
  @JsonKey(includeIfNull: false,name: 'entry_id')
  final String? entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  @JsonKey(includeIfNull: false,name: 'executed_at')
  final DateTime? executedAt;
  @JsonKey(name: 'execution_date')
  final DateTime executionDate;
  @JsonKey(includeIfNull: false,name: 'exported_at')
  final DateTime? exportedAt;
  final String id;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  @JsonKey(name: 'journal_id')
  final String journalId;

  /// Also the message id of its file, which the bank statement gives back.
  final String number;
  @JsonKey(name: 'payment_count')
  final int paymentCount;

  /// draft | approved | exported | executed | cancelled
  final String status;

  /// What the transfers still in the run add up to, in euros.
  final String total;

  /// The movement names the run as its batch: confirming the statement's proposals executes it.
  final bool certain;

  Map<String, Object?> toJson() => _$RunSuggestionToJson(this);
}
