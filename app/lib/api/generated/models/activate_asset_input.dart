// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'activate_asset_input.g.dart';

@JsonSerializable()
class ActivateAssetInput {
  const ActivateAssetInput({
    this.entryDate,
    this.version,
  });
  
  factory ActivateAssetInput.fromJson(Map<String, Object?> json) => _$ActivateAssetInputFromJson(json);
  
  /// The date of the entry that moves the value to the asset account. Default: the start date.
  @JsonKey(includeIfNull: false,name: 'entry_date')
  final DateTime? entryDate;
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$ActivateAssetInputToJson(this);
}
