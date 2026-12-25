// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'confirm_pick_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ConfirmPickInput _$ConfirmPickInputFromJson(Map<String, dynamic> json) =>
    ConfirmPickInput(
      quantity: json['quantity'] as String,
      locationId: json['location_id'] as String?,
      lotId: json['lot_id'] as String?,
      serialUnitId: json['serial_unit_id'] as String?,
      shortAction: json['short_action'] as String?,
      shortNote: json['short_note'] as String?,
      shortReason: json['short_reason'] as String?,
    );

Map<String, dynamic> _$ConfirmPickInputToJson(ConfirmPickInput instance) =>
    <String, dynamic>{
      'location_id': ?instance.locationId,
      'lot_id': ?instance.lotId,
      'quantity': instance.quantity,
      'serial_unit_id': ?instance.serialUnitId,
      'short_action': ?instance.shortAction,
      'short_note': ?instance.shortNote,
      'short_reason': ?instance.shortReason,
    };
