// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'aged_item.g.dart';

/// What an item left open on a day.
@JsonSerializable()
class AgedItem {
  const AgedItem({
    required this.accountId,
    required this.amount,
    required this.dueDate,
    required this.entryDate,
    required this.entryId,
    required this.label,
    required this.lineId,
    required this.open,
    required this.reference,
    required this.revaluation,
    this.amountCurrency,
    this.currency,
    this.entryNumber,
    this.openCurrency,
    this.partnerId,
    this.partnerType,
    this.sourceId,
    this.sourceType,
  });
  
  factory AgedItem.fromJson(Map<String, Object?> json) => _$AgedItemFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;

  /// The whole line in the company currency: positive for what is owed (by the customer, or to.
  /// the supplier), negative for a payment or credit.
  final String amount;

  /// The same in `currency`.
  @JsonKey(includeIfNull: false,name: 'amount_currency')
  final String? amountCurrency;
  @JsonKey(includeIfNull: false)
  final String? currency;

  /// The due date, or the date of the entry when it has none.
  @JsonKey(name: 'due_date')
  final DateTime dueDate;
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  final String label;
  @JsonKey(name: 'line_id')
  final String lineId;
  final String open;
  @JsonKey(includeIfNull: false,name: 'open_currency')
  final String? openCurrency;
  @JsonKey(includeIfNull: false,name: 'partner_id')
  final String? partnerId;
  @JsonKey(includeIfNull: false,name: 'partner_type')
  final String? partnerType;

  /// The number of the document, or what was written with a payment.
  final String reference;

  /// A revaluation, its undo, or the reversal of one: not something the partner owes.
  final bool revaluation;
  @JsonKey(includeIfNull: false,name: 'source_id')
  final String? sourceId;

  /// The kind of document, such as `customer_invoice` or `payment`.
  @JsonKey(includeIfNull: false,name: 'source_type')
  final String? sourceType;

  Map<String, Object?> toJson() => _$AgedItemToJson(this);
}
