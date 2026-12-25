// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'budget_line_input.g.dart';

/// Give either `year_amount` or `amounts`.
@JsonSerializable()
class BudgetLineInput {
  const BudgetLineInput({
    required this.accountId,
    this.amounts,
    this.analytics,
    this.notes,
    this.version,
    this.yearAmount,
  });
  
  factory BudgetLineInput.fromJson(Map<String, Object?> json) => _$BudgetLineInputFromJson(json);
  
  /// An income or expense account.
  @JsonKey(name: 'account_id')
  final String accountId;

  /// One per period of the year, in order.
  @JsonKey(includeIfNull: false)
  final List<String>? amounts;

  /// Analytic accounts, at most one per dimension.
  @JsonKey(includeIfNull: false)
  final List<String>? analytics;
  @JsonKey(includeIfNull: false)
  final String? notes;

  /// The version that was read, for `PUT`.
  @JsonKey(includeIfNull: false)
  final int? version;

  /// Spread evenly over the periods of the year.
  @JsonKey(includeIfNull: false,name: 'year_amount')
  final String? yearAmount;

  Map<String, Object?> toJson() => _$BudgetLineInputToJson(this);
}
