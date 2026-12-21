// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'line_input.g.dart';

/// One line of an entry to write: a debit or a credit in the company currency.
@JsonSerializable()
class LineInput {
  const LineInput({
    required this.accountId,
    this.amountCurrency,
    this.analytics,
    this.credit,
    this.currency,
    this.debit,
    this.dueDate,
    this.label,
    this.partnerId,
    this.partnerType,
    this.rate,
    this.taxCode,
    this.taxTags,
  });
  
  factory LineInput.fromJson(Map<String, Object?> json) => _$LineInputFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;

  /// The amount in `currency`, positive for a debit and negative for a credit. With no debit.
  /// and no credit, the company amount is this amount at `rate`.
  @JsonKey(includeIfNull: false,name: 'amount_currency')
  final String? amountCurrency;

  /// Analytic accounts of the line, at most one per dimension.
  @JsonKey(includeIfNull: false)
  final List<String>? analytics;
  @JsonKey(includeIfNull: false)
  final String? credit;

  /// The document currency, when it is not the company currency.
  @JsonKey(includeIfNull: false)
  final String? currency;

  /// In the company currency. A line has a debit or a credit, never both.
  @JsonKey(includeIfNull: false)
  final String? debit;
  @JsonKey(includeIfNull: false,name: 'due_date')
  final DateTime? dueDate;
  @JsonKey(includeIfNull: false)
  final String? label;
  @JsonKey(includeIfNull: false,name: 'partner_id')
  final String? partnerId;

  /// customer | supplier
  @JsonKey(includeIfNull: false,name: 'partner_type')
  final String? partnerType;

  /// Units of the company currency per unit of `currency`. Without it, the exchange rate of the.
  /// entry date is used.
  @JsonKey(includeIfNull: false)
  final String? rate;
  @JsonKey(includeIfNull: false,name: 'tax_code')
  final String? taxCode;
  @JsonKey(includeIfNull: false,name: 'tax_tags')
  final List<String>? taxTags;

  Map<String, Object?> toJson() => _$LineInputToJson(this);
}
