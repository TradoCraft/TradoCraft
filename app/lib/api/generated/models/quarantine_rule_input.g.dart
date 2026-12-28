// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'quarantine_rule_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

QuarantineRuleInput _$QuarantineRuleInputFromJson(Map<String, dynamic> json) =>
    QuarantineRuleInput(
      productId: json['product_id'] as String?,
      supplierId: json['supplier_id'] as String?,
    );

Map<String, dynamic> _$QuarantineRuleInputToJson(
  QuarantineRuleInput instance,
) => <String, dynamic>{
  'product_id': ?instance.productId,
  'supplier_id': ?instance.supplierId,
};
