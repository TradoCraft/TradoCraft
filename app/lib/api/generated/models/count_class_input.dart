// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'count_class_input.g.dart';

@JsonSerializable()
class CountClassInput {
  const CountClassInput({
    this.classValue,
  });
  
  factory CountClassInput.fromJson(Map<String, Object?> json) => _$CountClassInputFromJson(json);
  
  /// A | B | C; null goes back to the computed class.
  /// The name has been replaced because it contains a keyword. Original name: `class`.
  /// The name has been replaced because it contains a keyword. Original name: `class`.
  /// The name has been replaced because it contains a keyword. Original name: `class`.
  @JsonKey(includeIfNull: false,name: 'class')
  final String? classValue;

  Map<String, Object?> toJson() => _$CountClassInputToJson(this);
}
