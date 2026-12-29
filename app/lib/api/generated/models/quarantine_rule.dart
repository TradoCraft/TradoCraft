// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'quarantine_rule.g.dart';

@JsonSerializable()
class QuarantineRule {
  const QuarantineRule({
    required this.id,
    this.productCode,
    this.productId,
    this.productName,
    this.supplierId,
    this.supplierName,
  });
  
  factory QuarantineRule.fromJson(Map<String, Object?> json) => _$QuarantineRuleFromJson(json);
  
  final String id;
  @JsonKey(includeIfNull: false,name: 'product_code')
  final String? productCode;
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;
  @JsonKey(includeIfNull: false,name: 'product_name')
  final String? productName;
  @JsonKey(includeIfNull: false,name: 'supplier_id')
  final String? supplierId;
  @JsonKey(includeIfNull: false,name: 'supplier_name')
  final String? supplierName;

  Map<String, Object?> toJson() => _$QuarantineRuleToJson(this);
}
