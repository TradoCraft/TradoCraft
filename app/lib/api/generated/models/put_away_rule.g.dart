// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'put_away_rule.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PutAwayRule _$PutAwayRuleFromJson(Map<String, dynamic> json) => PutAwayRule(
  id: json['id'] as String,
  position: (json['position'] as num).toInt(),
  warehouseId: json['warehouse_id'] as String,
  familyId: json['family_id'] as String?,
  familyName: json['family_name'] as String?,
  location: json['location'] as String?,
  locationId: json['location_id'] as String?,
  productCode: json['product_code'] as String?,
  productId: json['product_id'] as String?,
  productName: json['product_name'] as String?,
  zone: json['zone'] as String?,
);

Map<String, dynamic> _$PutAwayRuleToJson(PutAwayRule instance) =>
    <String, dynamic>{
      'family_id': ?instance.familyId,
      'family_name': ?instance.familyName,
      'id': instance.id,
      'location': ?instance.location,
      'location_id': ?instance.locationId,
      'position': instance.position,
      'product_code': ?instance.productCode,
      'product_id': ?instance.productId,
      'product_name': ?instance.productName,
      'warehouse_id': instance.warehouseId,
      'zone': ?instance.zone,
    };
