// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'year_close_input.g.dart';

@JsonSerializable()
class YearCloseInput {
  const YearCloseInput({
    required this.result,
  });
  
  factory YearCloseInput.fromJson(Map<String, Object?> json) => _$YearCloseInputFromJson(json);
  
  /// The result of the preview that was seen: when it changed since, nothing is closed (409).
  final String result;

  Map<String, Object?> toJson() => _$YearCloseInputToJson(this);
}
