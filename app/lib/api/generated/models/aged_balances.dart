// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'aged_account.dart';
import 'aged_partner.dart';

part 'aged_balances.g.dart';

@JsonSerializable()
class AgedBalances {
  const AgedBalances({
    required this.accounts,
    required this.currency,
    required this.day,
    required this.days,
    required this.notDue,
    required this.overdue,
    required this.partners,
    required this.total,
  });
  
  factory AgedBalances.fromJson(Map<String, Object?> json) => _$AgedBalancesFromJson(json);
  
  final List<AgedAccount> accounts;

  /// The company currency, of every amount.
  final String currency;
  final DateTime day;

  /// Where the overdue columns end, in days. There is one column more, for what is older.
  final List<int> days;
  @JsonKey(name: 'not_due')
  final String notDue;
  final List<String> overdue;

  /// By name; what has no partner comes last.
  final List<AgedPartner> partners;
  final String total;

  Map<String, Object?> toJson() => _$AgedBalancesToJson(this);
}
