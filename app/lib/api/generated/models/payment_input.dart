// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'payment_input.g.dart';

@JsonSerializable()
class PaymentInput {
  const PaymentInput({
    required this.amount,
    required this.date,
    required this.journalId,
    required this.partnerId,
    required this.partnerType,
    this.currency,
    this.discount,
    this.lineIds,
    this.reference,
  });
  
  factory PaymentInput.fromJson(Map<String, Object?> json) => _$PaymentInputFromJson(json);
  
  /// What was received or paid, in `currency`.
  final String amount;

  /// The currency of the payment; the company currency when left out.
  @JsonKey(includeIfNull: false)
  final String? currency;
  final DateTime date;

  /// An early-payment discount, in `currency`, that settles the rest of the open items.
  @JsonKey(includeIfNull: false)
  final String? discount;

  /// A bank or cash journal with a default account.
  @JsonKey(name: 'journal_id')
  final String journalId;

  /// The open items of the partner that the payment settles; none leaves it open on the.
  /// account, to reconcile later.
  @JsonKey(includeIfNull: false,name: 'line_ids')
  final List<String>? lineIds;
  @JsonKey(name: 'partner_id')
  final String partnerId;

  /// customer (a receipt) | supplier (a payment)
  @JsonKey(name: 'partner_type')
  final String partnerType;
  @JsonKey(includeIfNull: false)
  final String? reference;

  Map<String, Object?> toJson() => _$PaymentInputToJson(this);
}
