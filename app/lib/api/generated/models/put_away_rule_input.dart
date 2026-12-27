// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'put_away_rule_input.g.dart';

/// A rule is for a product, for a family, or (without either) for everything; it names a location.
/// or a zone.
@JsonSerializable()
class PutAwayRuleInput {
  const PutAwayRuleInput({
    required this.warehouseId,
    this.familyId,
    this.locationId,
    this.position,
    this.productId,
    this.zone,
  });
  
  factory PutAwayRuleInput.fromJson(Map<String, Object?> json) => _$PutAwayRuleInputFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'family_id')
  final String? familyId;
  @JsonKey(includeIfNull: false,name: 'location_id')
  final String? locationId;

  /// The order among rules for the same goods; the lowest comes first.
  @JsonKey(includeIfNull: false)
  final int? position;
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;
  @JsonKey(name: 'warehouse_id')
  final String warehouseId;

  /// Any storage or picking location of this zone.
  @JsonKey(includeIfNull: false)
  final String? zone;

  Map<String, Object?> toJson() => _$PutAwayRuleInputToJson(this);
}
