// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'same_bank_line.g.dart';

@JsonSerializable()
class SameBankLine {
  const SameBankLine({
    required this.duplicateOf,
  });
  
  factory SameBankLine.fromJson(Map<String, Object?> json) => _$SameBankLineFromJson(json);
  
  /// `possible_duplicate_of` as it was looked at.
  @JsonKey(name: 'duplicate_of')
  final String duplicateOf;

  Map<String, Object?> toJson() => _$SameBankLineToJson(this);
}
