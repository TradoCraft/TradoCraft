// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'count_class.g.dart';

@JsonSerializable()
class CountClass {
  const CountClass({
    required this.classValue,
    required this.computedClass,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.unit,
    required this.unknownQuantity,
    this.fixedClass,
    this.olderValue,
    this.value,
  });
  
  factory CountClass.fromJson(Map<String, Object?> json) => _$CountClassFromJson(json);
  
  /// The class that is used: the one set by hand, else the computed one.
  /// The name has been replaced because it contains a keyword. Original name: `class`.
  @JsonKey(name: 'class')
  final String classValue;
  @JsonKey(name: 'computed_class')
  final String computedClass;
  @JsonKey(includeIfNull: false,name: 'fixed_class')
  final String? fixedClass;

  /// The part of `value` from before average costing. Only with `inventory.cost`.
  @JsonKey(includeIfNull: false,name: 'older_value')
  final String? olderValue;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  final String unit;

  /// Used without a known cost; not in `value`.
  @JsonKey(name: 'unknown_quantity')
  final String unknownQuantity;

  /// Value of what was used, in the company currency. Only with `inventory.cost`.
  @JsonKey(includeIfNull: false)
  final String? value;

  Map<String, Object?> toJson() => _$CountClassToJson(this);
}
