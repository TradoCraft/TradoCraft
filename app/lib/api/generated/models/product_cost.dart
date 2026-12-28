// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'cost_change.dart';

part 'product_cost.g.dart';

/// What a product is worth in the stock now, and what made it so.
@JsonSerializable()
class ProductCost {
  const ProductCost({
    required this.currency,
    required this.items,
    required this.quantity,
    required this.total,
    required this.value,
    this.averageCost,
  });
  
  factory ProductCost.fromJson(Map<String, Object?> json) => _$ProductCostFromJson(json);
  
  /// value / quantity; empty without stock.
  @JsonKey(includeIfNull: false,name: 'average_cost')
  final String? averageCost;

  /// The company currency.
  final String currency;

  /// Newest first.
  final List<CostChange> items;

  /// What is in stock, goods on their way between warehouses included.
  final String quantity;
  final int total;
  final String value;

  Map<String, Object?> toJson() => _$ProductCostToJson(this);
}
