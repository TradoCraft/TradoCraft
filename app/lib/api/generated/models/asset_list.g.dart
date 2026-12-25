// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'asset_list.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AssetList _$AssetListFromJson(Map<String, dynamic> json) => AssetList(
  items: (json['items'] as List<dynamic>)
      .map((e) => Asset.fromJson(e as Map<String, dynamic>))
      .toList(),
  total: (json['total'] as num).toInt(),
);

Map<String, dynamic> _$AssetListToJson(AssetList instance) => <String, dynamic>{
  'items': instance.items,
  'total': instance.total,
};
