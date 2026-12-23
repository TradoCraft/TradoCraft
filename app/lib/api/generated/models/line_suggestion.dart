// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'line_suggestion.g.dart';

@JsonSerializable()
class LineSuggestion {
  const LineSuggestion({
    required this.accountCode,
    required this.accountId,
    required this.amount,
    required this.entryDate,
    required this.entryId,
    required this.journalCode,
    required this.label,
    required this.lineId,
    required this.reference,
    required this.residual,
    required this.certain,
    required this.reasons,
    this.amountCurrency,
    this.currency,
    this.dueDate,
    this.entryNumber,
    this.partnerId,
    this.partnerName,
    this.partnerType,
    this.residualCurrency,
    this.sourceId,
    this.sourceType,
  });
  
  factory LineSuggestion.fromJson(Map<String, Object?> json) => _$LineSuggestionFromJson(json);
  
  @JsonKey(name: 'account_code')
  final String accountCode;
  @JsonKey(name: 'account_id')
  final String accountId;

  /// The line, positive for a debit, in the company currency.
  final String amount;
  @JsonKey(includeIfNull: false,name: 'amount_currency')
  final String? amountCurrency;
  @JsonKey(includeIfNull: false)
  final String? currency;
  @JsonKey(includeIfNull: false,name: 'due_date')
  final DateTime? dueDate;
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  final String label;
  @JsonKey(name: 'line_id')
  final String lineId;
  @JsonKey(includeIfNull: false,name: 'partner_id')
  final String? partnerId;
  @JsonKey(includeIfNull: false,name: 'partner_name')
  final String? partnerName;
  @JsonKey(includeIfNull: false,name: 'partner_type')
  final String? partnerType;
  final String reference;

  /// What is still open of it.
  final String residual;
  @JsonKey(includeIfNull: false,name: 'residual_currency')
  final String? residualCurrency;
  @JsonKey(includeIfNull: false,name: 'source_id')
  final String? sourceId;
  @JsonKey(includeIfNull: false,name: 'source_type')
  final String? sourceType;

  /// The only item that both the reference and the amount point at: confirming the statement's.
  /// proposals books the movement against it.
  final bool certain;

  /// What points at the item: reference, amount, name.
  final List<String> reasons;

  Map<String, Object?> toJson() => _$LineSuggestionToJson(this);
}
