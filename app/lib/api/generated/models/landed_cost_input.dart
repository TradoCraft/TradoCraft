// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'landed_cost_basis.dart';

part 'landed_cost_input.g.dart';

/// The goods receipt lines an invoice line is spread over.
@JsonSerializable()
class LandedCostInput {
  const LandedCostInput({
    required this.basis,
    required this.goodsReceiptLineIds,
  });
  
  factory LandedCostInput.fromJson(Map<String, Object?> json) => _$LandedCostInputFromJson(json);
  
  final LandedCostBasis basis;
  @JsonKey(name: 'goods_receipt_line_ids')
  final List<String> goodsReceiptLineIds;

  Map<String, Object?> toJson() => _$LandedCostInputToJson(this);
}
