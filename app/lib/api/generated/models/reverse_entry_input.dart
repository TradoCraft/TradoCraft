// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'reverse_entry_input.g.dart';

@JsonSerializable()
class ReverseEntryInput {
  const ReverseEntryInput({
    this.date,
    this.memo,
  });
  
  factory ReverseEntryInput.fromJson(Map<String, Object?> json) => _$ReverseEntryInputFromJson(json);
  
  /// The date of the reversal (default: the date of the entry it reverses).
  @JsonKey(includeIfNull: false)
  final DateTime? date;
  @JsonKey(includeIfNull: false)
  final String? memo;

  Map<String, Object?> toJson() => _$ReverseEntryInputToJson(this);
}
