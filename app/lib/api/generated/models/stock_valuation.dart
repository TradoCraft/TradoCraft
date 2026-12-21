// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'valuation_line.dart';

part 'stock_valuation.g.dart';

@JsonSerializable()
class StockValuation {
  const StockValuation({
    required this.currency,
    required this.lines,
    required this.totalValue,
    this.date,
  });
  
  factory StockValuation.fromJson(Map<String, Object?> json) => _$StockValuationFromJson(json);
  
  /// The company currency.
  final String currency;

  /// The day the value is at the end of; empty for now.
  @JsonKey(includeIfNull: false)
  final DateTime? date;
  final List<ValuationLine> lines;
  @JsonKey(name: 'total_value')
  final String totalValue;

  Map<String, Object?> toJson() => _$StockValuationToJson(this);
}
