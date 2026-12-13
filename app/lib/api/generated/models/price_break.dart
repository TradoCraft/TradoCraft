// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'price_break.g.dart';

/// One price of a set: from `min_quantity` up, a unit costs `unit_price`.
@JsonSerializable()
class PriceBreak {
  const PriceBreak({
    required this.minQuantity,
    required this.unitPrice,
  });
  
  factory PriceBreak.fromJson(Map<String, Object?> json) => _$PriceBreakFromJson(json);
  
  @JsonKey(name: 'min_quantity')
  final String minQuantity;
  @JsonKey(name: 'unit_price')
  final String unitPrice;

  Map<String, Object?> toJson() => _$PriceBreakToJson(this);
}
