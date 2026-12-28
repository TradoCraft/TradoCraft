// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'count_class_page.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CountClassPage _$CountClassPageFromJson(Map<String, dynamic> json) =>
    CountClassPage(
      items: (json['items'] as List<dynamic>)
          .map((e) => CountClass.fromJson(e as Map<String, dynamic>))
          .toList(),
      total: (json['total'] as num).toInt(),
    );

Map<String, dynamic> _$CountClassPageToJson(CountClassPage instance) =>
    <String, dynamic>{'items': instance.items, 'total': instance.total};
