// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'put_away_rule_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PutAwayRuleInput _$PutAwayRuleInputFromJson(Map<String, dynamic> json) =>
    PutAwayRuleInput(
      warehouseId: json['warehouse_id'] as String,
      familyId: json['family_id'] as String?,
      locationId: json['location_id'] as String?,
      position: (json['position'] as num?)?.toInt(),
      productId: json['product_id'] as String?,
      zone: json['zone'] as String?,
    );

Map<String, dynamic> _$PutAwayRuleInputToJson(PutAwayRuleInput instance) =>
    <String, dynamic>{
      'family_id': ?instance.familyId,
      'location_id': ?instance.locationId,
      'position': ?instance.position,
      'product_id': ?instance.productId,
      'warehouse_id': instance.warehouseId,
      'zone': ?instance.zone,
    };
