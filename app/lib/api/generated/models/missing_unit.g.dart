// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'missing_unit.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MissingUnit _$MissingUnitFromJson(Map<String, dynamic> json) => MissingUnit(
  action: MissingAction.fromJson(json['action'] as String),
  serialUnitId: json['serial_unit_id'] as String,
  locationId: json['location_id'] as String?,
);

Map<String, dynamic> _$MissingUnitToJson(MissingUnit instance) =>
    <String, dynamic>{
      'action': instance.action,
      'location_id': ?instance.locationId,
      'serial_unit_id': instance.serialUnitId,
    };
