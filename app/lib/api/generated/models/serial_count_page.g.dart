// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'serial_count_page.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SerialCountPage _$SerialCountPageFromJson(Map<String, dynamic> json) =>
    SerialCountPage(
      items: (json['items'] as List<dynamic>)
          .map((e) => SerialCount.fromJson(e as Map<String, dynamic>))
          .toList(),
      total: (json['total'] as num).toInt(),
    );

Map<String, dynamic> _$SerialCountPageToJson(SerialCountPage instance) =>
    <String, dynamic>{'items': instance.items, 'total': instance.total};
