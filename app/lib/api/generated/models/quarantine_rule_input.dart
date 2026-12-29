// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'quarantine_rule_input.g.dart';

@JsonSerializable()
class QuarantineRuleInput {
  const QuarantineRuleInput({
    this.productId,
    this.supplierId,
  });
  
  factory QuarantineRuleInput.fromJson(Map<String, Object?> json) => _$QuarantineRuleInputFromJson(json);
  
  /// A product with lots; give either this or a supplier.
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;
  @JsonKey(includeIfNull: false,name: 'supplier_id')
  final String? supplierId;

  Map<String, Object?> toJson() => _$QuarantineRuleInputToJson(this);
}
