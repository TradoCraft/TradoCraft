// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'valuation_line.g.dart';

/// One product in the stock valuation.
@JsonSerializable()
class ValuationLine {
  const ValuationLine({
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.quantity,
    required this.unit,
    required this.value,
    this.averageCost,
  });
  
  factory ValuationLine.fromJson(Map<String, Object?> json) => _$ValuationLineFromJson(json);
  
  /// value / quantity; empty without stock.
  @JsonKey(includeIfNull: false,name: 'average_cost')
  final String? averageCost;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  final String quantity;
  final String unit;

  /// In the company currency.
  final String value;

  Map<String, Object?> toJson() => _$ValuationLineToJson(this);
}
