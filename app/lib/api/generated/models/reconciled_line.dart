// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'reconciled_line.g.dart';

@JsonSerializable()
class ReconciledLine {
  const ReconciledLine({
    required this.amount,
    required this.entryDate,
    required this.entryId,
    required this.label,
    required this.lineId,
    this.amountCurrency,
    this.currency,
    this.entryNumber,
  });
  
  factory ReconciledLine.fromJson(Map<String, Object?> json) => _$ReconciledLineFromJson(json);
  
  /// What the reconciliation took of the line, positive for a debit, in the company currency.
  final String amount;

  /// The same in the line's currency (none for a line in the company currency).
  @JsonKey(includeIfNull: false,name: 'amount_currency')
  final String? amountCurrency;
  @JsonKey(includeIfNull: false)
  final String? currency;
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  final String label;
  @JsonKey(name: 'line_id')
  final String lineId;

  Map<String, Object?> toJson() => _$ReconciledLineToJson(this);
}
