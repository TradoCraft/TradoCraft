// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'accuracy_product.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccuracyProduct _$AccuracyProductFromJson(Map<String, dynamic> json) =>
    AccuracyProduct(
      figures: AccuracyFigures.fromJson(
        json['figures'] as Map<String, dynamic>,
      ),
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
    );

Map<String, dynamic> _$AccuracyProductToJson(AccuracyProduct instance) =>
    <String, dynamic>{
      'figures': instance.figures,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
    };
