// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'statement_item.dart';

part 'statement_currency.g.dart';

/// The items in one currency.
@JsonSerializable()
class StatementCurrency {
  const StatementCurrency({
    required this.currency,
    required this.items,
    required this.overdue,
    required this.total,
  });
  
  factory StatementCurrency.fromJson(Map<String, Object?> json) => _$StatementCurrencyFromJson(json);
  
  final String currency;
  final List<StatementItem> items;

  /// The part of the items that is overdue, before those payments and credits.
  final String overdue;

  /// What is owed, less payments and credits that no invoice took yet.
  final String total;

  Map<String, Object?> toJson() => _$StatementCurrencyToJson(this);
}
