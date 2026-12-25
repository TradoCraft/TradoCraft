// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pick_list_page.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PickListPage _$PickListPageFromJson(Map<String, dynamic> json) => PickListPage(
  items: (json['items'] as List<dynamic>)
      .map((e) => PickListSummary.fromJson(e as Map<String, dynamic>))
      .toList(),
  total: (json['total'] as num).toInt(),
);

Map<String, dynamic> _$PickListPageToJson(PickListPage instance) =>
    <String, dynamic>{'items': instance.items, 'total': instance.total};
