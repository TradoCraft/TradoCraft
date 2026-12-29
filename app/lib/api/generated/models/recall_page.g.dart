// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'recall_page.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RecallPage _$RecallPageFromJson(Map<String, dynamic> json) => RecallPage(
  items: (json['items'] as List<dynamic>)
      .map((e) => Recall.fromJson(e as Map<String, dynamic>))
      .toList(),
  total: (json['total'] as num).toInt(),
);

Map<String, dynamic> _$RecallPageToJson(RecallPage instance) =>
    <String, dynamic>{'items': instance.items, 'total': instance.total};
