// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'serial_count_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SerialCountDetail _$SerialCountDetailFromJson(Map<String, dynamic> json) =>
    SerialCountDetail(
      blind: json['blind'] as bool,
      count: SerialCount.fromJson(json['count'] as Map<String, dynamic>),
      units: (json['units'] as List<dynamic>)
          .map((e) => SerialCountUnit.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$SerialCountDetailToJson(SerialCountDetail instance) =>
    <String, dynamic>{
      'blind': instance.blind,
      'count': instance.count,
      'units': instance.units,
    };
