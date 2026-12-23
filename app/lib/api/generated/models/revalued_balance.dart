// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'revalued_balance.g.dart';

/// The open items of one account in one currency.
@JsonSerializable()
class RevaluedBalance {
  const RevaluedBalance({
    required this.accountCode,
    required this.accountId,
    required this.accountName,
    required this.booked,
    required this.currency,
    required this.gain,
    required this.loss,
    required this.open,
    required this.rate,
    required this.rateDate,
    required this.value,
  });
  
  factory RevaluedBalance.fromJson(Map<String, Object?> json) => _$RevaluedBalanceFromJson(json);
  
  @JsonKey(name: 'account_code')
  final String accountCode;
  @JsonKey(name: 'account_id')
  final String accountId;
  @JsonKey(name: 'account_name')
  final String accountName;

  /// What it is booked at, in the company currency.
  final String booked;
  final String currency;
  final String gain;
  final String loss;

  /// What is open in `currency`, positive for a debit.
  final String open;

  /// Units of the company currency per unit of `currency`.
  final String rate;

  /// The day the rate was entered for: the latest on or before the day asked.
  @JsonKey(name: 'rate_date')
  final DateTime rateDate;

  /// What it is worth at that rate.
  final String value;

  Map<String, Object?> toJson() => _$RevaluedBalanceToJson(this);
}
