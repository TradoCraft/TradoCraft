// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'post_input.g.dart';

@JsonSerializable()
class PostInput {
  const PostInput({
    this.version,
  });
  
  factory PostInput.fromJson(Map<String, Object?> json) => _$PostInputFromJson(json);
  
  /// The version that was read: posting refuses a draft changed since.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$PostInputToJson(this);
}
