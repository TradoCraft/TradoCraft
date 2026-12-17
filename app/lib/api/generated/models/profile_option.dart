// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'profile_option.g.dart';

/// One option of a `choice` field in a profile: [`ChoiceOption`], with unknown keys refused.
@JsonSerializable()
class ProfileOption {
  const ProfileOption({
    required this.value,
    this.labels,
  });
  
  factory ProfileOption.fromJson(Map<String, Object?> json) => _$ProfileOptionFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final Map<String, String>? labels;
  final String value;

  Map<String, Object?> toJson() => _$ProfileOptionToJson(this);
}
