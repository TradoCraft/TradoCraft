// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'lot_status_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LotStatusInput _$LotStatusInputFromJson(Map<String, dynamic> json) =>
    LotStatusInput(
      from: LotStatus.fromJson(json['from'] as String),
      to: LotStatus.fromJson(json['to'] as String),
      reason: json['reason'] as String?,
    );

Map<String, dynamic> _$LotStatusInputToJson(LotStatusInput instance) =>
    <String, dynamic>{
      'from': instance.from,
      'reason': ?instance.reason,
      'to': instance.to,
    };
