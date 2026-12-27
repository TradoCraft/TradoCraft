// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'put_away_list.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PutAwayList _$PutAwayListFromJson(Map<String, dynamic> json) => PutAwayList(
  hasReceiving: json['has_receiving'] as bool,
  lines: (json['lines'] as List<dynamic>)
      .map((e) => PutAwayLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  warehouseId: json['warehouse_id'] as String,
);

Map<String, dynamic> _$PutAwayListToJson(PutAwayList instance) =>
    <String, dynamic>{
      'has_receiving': instance.hasReceiving,
      'lines': instance.lines,
      'warehouse_id': instance.warehouseId,
    };
