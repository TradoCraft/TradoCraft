// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'lot_page.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LotPage _$LotPageFromJson(Map<String, dynamic> json) => LotPage(
  items: (json['items'] as List<dynamic>)
      .map((e) => Lot.fromJson(e as Map<String, dynamic>))
      .toList(),
  total: (json['total'] as num).toInt(),
);

Map<String, dynamic> _$LotPageToJson(LotPage instance) => <String, dynamic>{
  'items': instance.items,
  'total': instance.total,
};
