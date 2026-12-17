// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'choice_option.g.dart';

/// One option of a `choice`.
@JsonSerializable()
class ChoiceOption {
  const ChoiceOption({
    required this.value,
    this.labels,
  });
  
  factory ChoiceOption.fromJson(Map<String, Object?> json) => _$ChoiceOptionFromJson(json);
  
  /// What a person sees, by ISO 639-1 language code; a client shows `value` when it has none.
  @JsonKey(includeIfNull: false)
  final Map<String, String>? labels;

  /// What is stored and what an import file holds.
  final String value;

  Map<String, Object?> toJson() => _$ChoiceOptionToJson(this);
}
