// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'bank_line_part.g.dart';

/// A part of a movement: what a partner paid or was paid, or an amount on another account such.
/// as bank costs.
@JsonSerializable()
class BankLinePart {
  const BankLinePart({
    required this.amount,
    this.accountId,
    this.amountCurrency,
    this.analytics,
    this.currency,
    this.discount,
    this.label,
    this.lineIds,
    this.partnerId,
    this.partnerType,
  });
  
  factory BankLinePart.fromJson(Map<String, Object?> json) => _$BankLinePartFromJson(json);
  
  /// The account of a part without a partner.
  @JsonKey(includeIfNull: false,name: 'account_id')
  final String? accountId;

  /// In the currency of the account, positive for money received. The parts add up to the.
  /// movement; a difference is a part of its own, of either sign.
  final String amount;
  @JsonKey(includeIfNull: false,name: 'amount_currency')
  final String? amountCurrency;

  /// Analytic accounts of that account, at most one per dimension.
  @JsonKey(includeIfNull: false)
  final List<String>? analytics;

  /// The currency of the items, when it is not that of an account in the company currency,.
  /// and what the part settles in it, signed as `amount`. The rate the bank used follows.
  @JsonKey(includeIfNull: false)
  final String? currency;

  /// An early-payment discount that settles the rest of those items, as a positive amount.
  @JsonKey(includeIfNull: false)
  final String? discount;
  @JsonKey(includeIfNull: false)
  final String? label;

  /// The open items the part settles; none leaves it open on the account of the partner.
  @JsonKey(includeIfNull: false,name: 'line_ids')
  final List<String>? lineIds;
  @JsonKey(includeIfNull: false,name: 'partner_id')
  final String? partnerId;

  /// customer | supplier
  @JsonKey(includeIfNull: false,name: 'partner_type')
  final String? partnerType;

  Map<String, Object?> toJson() => _$BankLinePartToJson(this);
}
