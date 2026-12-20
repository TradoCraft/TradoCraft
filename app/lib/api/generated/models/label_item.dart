// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'label_item.g.dart';

@JsonSerializable()
class LabelItem {
  const LabelItem({
    required this.id,
    required this.kind,
    this.copies,
  });
  
  factory LabelItem.fromJson(Map<String, Object?> json) => _$LabelItemFromJson(json);
  
  /// How many of this label (1 to 100, default 1).
  @JsonKey(includeIfNull: false)
  final int? copies;
  final String id;

  /// location | lot | serial_unit | product
  final String kind;

  Map<String, Object?> toJson() => _$LabelItemToJson(this);
}
