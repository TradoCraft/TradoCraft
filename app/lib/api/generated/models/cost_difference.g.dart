// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'cost_difference.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CostDifference _$CostDifferenceFromJson(Map<String, dynamic> json) =>
    CostDifference(
      costQuantity: json['cost_quantity'] as String,
      costValue: json['cost_value'] as String,
      ledgerQuantity: json['ledger_quantity'] as String,
      ledgerValue: json['ledger_value'] as String,
      productId: json['product_id'] as String,
    );

Map<String, dynamic> _$CostDifferenceToJson(CostDifference instance) =>
    <String, dynamic>{
      'cost_quantity': instance.costQuantity,
      'cost_value': instance.costValue,
      'ledger_quantity': instance.ledgerQuantity,
      'ledger_value': instance.ledgerValue,
      'product_id': instance.productId,
    };
