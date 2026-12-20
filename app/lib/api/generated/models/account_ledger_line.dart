// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'account_ledger_line.g.dart';

@JsonSerializable()
class AccountLedgerLine {
  const AccountLedgerLine({
    required this.balance,
    required this.credit,
    required this.debit,
    required this.entryDate,
    required this.entryId,
    required this.journalCode,
    required this.label,
    required this.lineId,
    required this.number,
    required this.reference,
    this.amountCurrency,
    this.currency,
    this.partnerId,
    this.partnerType,
    this.sourceId,
    this.sourceType,
  });
  
  factory AccountLedgerLine.fromJson(Map<String, Object?> json) => _$AccountLedgerLineFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'amount_currency')
  final String? amountCurrency;

  /// The running balance (debit - credit) after this line.
  final String balance;
  final String credit;
  @JsonKey(includeIfNull: false)
  final String? currency;
  final String debit;
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(name: 'journal_code')
  final String journalCode;
  final String label;
  @JsonKey(name: 'line_id')
  final String lineId;
  final String number;
  @JsonKey(includeIfNull: false,name: 'partner_id')
  final String? partnerId;
  @JsonKey(includeIfNull: false,name: 'partner_type')
  final String? partnerType;
  final String reference;
  @JsonKey(includeIfNull: false,name: 'source_id')
  final String? sourceId;

  /// The document behind the entry, for the drill-down.
  @JsonKey(includeIfNull: false,name: 'source_type')
  final String? sourceType;

  Map<String, Object?> toJson() => _$AccountLedgerLineToJson(this);
}
