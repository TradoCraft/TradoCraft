// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'count_class.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CountClass _$CountClassFromJson(Map<String, dynamic> json) => CountClass(
  classValue: json['class'] as String,
  computedClass: json['computed_class'] as String,
  productCode: json['product_code'] as String,
  productId: json['product_id'] as String,
  productName: json['product_name'] as String,
  unit: json['unit'] as String,
  unknownQuantity: json['unknown_quantity'] as String,
  fixedClass: json['fixed_class'] as String?,
  olderValue: json['older_value'] as String?,
  value: json['value'] as String?,
);

Map<String, dynamic> _$CountClassToJson(CountClass instance) =>
    <String, dynamic>{
      'class': instance.classValue,
      'computed_class': instance.computedClass,
      'fixed_class': ?instance.fixedClass,
      'older_value': ?instance.olderValue,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'unit': instance.unit,
      'unknown_quantity': instance.unknownQuantity,
      'value': ?instance.value,
    };
