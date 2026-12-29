// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'quarantine_rule.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QuarantineRule _$QuarantineRuleFromJson(Map<String, dynamic> json) =>
    QuarantineRule(
      id: json['id'] as String,
      productCode: json['product_code'] as String?,
      productId: json['product_id'] as String?,
      productName: json['product_name'] as String?,
      supplierId: json['supplier_id'] as String?,
      supplierName: json['supplier_name'] as String?,
    );

Map<String, dynamic> _$QuarantineRuleToJson(QuarantineRule instance) =>
    <String, dynamic>{
      'id': instance.id,
      'product_code': ?instance.productCode,
      'product_id': ?instance.productId,
      'product_name': ?instance.productName,
      'supplier_id': ?instance.supplierId,
      'supplier_name': ?instance.supplierName,
    };
