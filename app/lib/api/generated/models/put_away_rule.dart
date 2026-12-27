// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'put_away_rule.g.dart';

@JsonSerializable()
class PutAwayRule {
  const PutAwayRule({
    required this.id,
    required this.position,
    required this.warehouseId,
    this.familyId,
    this.familyName,
    this.location,
    this.locationId,
    this.productCode,
    this.productId,
    this.productName,
    this.zone,
  });
  
  factory PutAwayRule.fromJson(Map<String, Object?> json) => _$PutAwayRuleFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'family_id')
  final String? familyId;
  @JsonKey(includeIfNull: false,name: 'family_name')
  final String? familyName;
  final String id;

  /// `WAREHOUSE/LOCATION`
  @JsonKey(includeIfNull: false)
  final String? location;
  @JsonKey(includeIfNull: false,name: 'location_id')
  final String? locationId;
  final int position;
  @JsonKey(includeIfNull: false,name: 'product_code')
  final String? productCode;
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;
  @JsonKey(includeIfNull: false,name: 'product_name')
  final String? productName;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;
  @JsonKey(includeIfNull: false)
  final String? zone;

  Map<String, Object?> toJson() => _$PutAwayRuleToJson(this);
}
