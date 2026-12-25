// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'undo_asset_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

UndoAssetInput _$UndoAssetInputFromJson(Map<String, dynamic> json) =>
    UndoAssetInput(
      date: json['date'] == null
          ? null
          : DateTime.parse(json['date'] as String),
    );

Map<String, dynamic> _$UndoAssetInputToJson(UndoAssetInput instance) =>
    <String, dynamic>{'date': ?instance.date?.toIso8601String()};
