// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'entry_list.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EntryList _$EntryListFromJson(Map<String, dynamic> json) => EntryList(
  items: (json['items'] as List<dynamic>)
      .map((e) => JournalEntrySummary.fromJson(e as Map<String, dynamic>))
      .toList(),
  total: (json['total'] as num).toInt(),
);

Map<String, dynamic> _$EntryListToJson(EntryList instance) => <String, dynamic>{
  'items': instance.items,
  'total': instance.total,
};
