// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'label_item.dart';

part 'label_request.g.dart';

@JsonSerializable()
class LabelRequest {
  const LabelRequest({
    required this.items,
    this.lang,
    this.size,
  });
  
  factory LabelRequest.fromJson(Map<String, Object?> json) => _$LabelRequestFromJson(json);
  
  final List<LabelItem> items;

  /// ISO 639-1 code; default: the language of the user.
  @JsonKey(includeIfNull: false)
  final String? lang;

  /// `62x29`, `57x32`, `100x50` (default) or `100x150` (millimetres, one label per page, for a.
  /// label printer), or `a4` (a sheet of 3 x 8 labels of 70 x 37 mm).
  @JsonKey(includeIfNull: false)
  final String? size;

  Map<String, Object?> toJson() => _$LabelRequestToJson(this);
}
