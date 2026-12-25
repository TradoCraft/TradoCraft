// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'account_selector.dart';

part 'layout_line.g.dart';

/// One line of a report.
@JsonSerializable()
class LayoutLine {
  const LayoutLine({
    required this.code,
    required this.label,
    required this.lineType,
    this.accounts,
    this.add,
    this.labelTranslations,
    this.level,
    this.sign,
    this.subtract,
  });
  
  factory LayoutLine.fromJson(Map<String, Object?> json) => _$LayoutLineFromJson(json);
  
  /// `accounts`: an account belongs to the line when one of these matches. An account counts.
  /// once, on the first line of the layout that matches. `cash_opening`: which accounts are.
  /// cash; no other line takes those.
  @JsonKey(includeIfNull: false)
  final List<AccountSelector>? accounts;

  /// `total`: the codes of the earlier lines it adds.
  @JsonKey(includeIfNull: false)
  final List<String>? add;

  /// Lower-case letters, digits and _; unique in the layout. Totals refer to it.
  final String code;
  final String label;

  /// The label in other languages: `{"nl": "Omzet"}`.
  @JsonKey(includeIfNull: false,name: 'label_translations')
  final Map<String, String>? labelTranslations;

  /// How far it is indented, 0 to 5.
  @JsonKey(includeIfNull: false)
  final int? level;

  /// heading (text only) | accounts | total | result_year and result_earlier (a balance sheet.
  /// has both: the profit of this year and of earlier years that is not in an equity account.
  /// yet) | cash_opening and cash_closing (a cash flow statement has both, and result_year for.
  /// the profit of its periods: the cash before and after them; and, together or not at all,.
  /// disposal_result, which takes the profit on sold and disposed assets out of the result, and.
  /// disposal_proceeds, what they brought in: the accounts then leave those entries out).
  @JsonKey(name: 'line_type')
  final String lineType;

  /// The side that shows as a positive amount: debit | credit.
  @JsonKey(includeIfNull: false)
  final String? sign;

  /// `total`: the codes of the earlier lines it subtracts.
  @JsonKey(includeIfNull: false)
  final List<String>? subtract;

  Map<String, Object?> toJson() => _$LayoutLineToJson(this);
}
