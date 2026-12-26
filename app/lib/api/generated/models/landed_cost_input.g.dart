// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'landed_cost_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LandedCostInput _$LandedCostInputFromJson(Map<String, dynamic> json) =>
    LandedCostInput(
      basis: LandedCostBasis.fromJson(json['basis'] as String),
      goodsReceiptLineIds: (json['goods_receipt_line_ids'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
    );

Map<String, dynamic> _$LandedCostInputToJson(LandedCostInput instance) =>
    <String, dynamic>{
      'basis': instance.basis,
      'goods_receipt_line_ids': instance.goodsReceiptLineIds,
    };
