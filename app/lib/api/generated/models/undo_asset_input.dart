// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'undo_asset_input.g.dart';

@JsonSerializable()
class UndoAssetInput {
  const UndoAssetInput({
    this.date,
  });
  
  factory UndoAssetInput.fromJson(Map<String, Object?> json) => _$UndoAssetInputFromJson(json);
  
  /// The date of the reversal. Default: the date of the entry it takes back.
  @JsonKey(includeIfNull: false)
  final DateTime? date;

  Map<String, Object?> toJson() => _$UndoAssetInputToJson(this);
}
