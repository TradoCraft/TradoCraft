// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'asset.dart';

part 'asset_list.g.dart';

@JsonSerializable()
class AssetList {
  const AssetList({
    required this.items,
    required this.total,
  });
  
  factory AssetList.fromJson(Map<String, Object?> json) => _$AssetListFromJson(json);
  
  final List<Asset> items;
  final int total;

  Map<String, Object?> toJson() => _$AssetListToJson(this);
}
