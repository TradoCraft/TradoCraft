// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'accuracy_figures.dart';

part 'accuracy_product.g.dart';

@JsonSerializable()
class AccuracyProduct {
  const AccuracyProduct({
    required this.figures,
    required this.productCode,
    required this.productId,
    required this.productName,
  });
  
  factory AccuracyProduct.fromJson(Map<String, Object?> json) => _$AccuracyProductFromJson(json);
  
  final AccuracyFigures figures;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  Map<String, Object?> toJson() => _$AccuracyProductToJson(this);
}
