// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'missing_unit.dart';

part 'serial_count_posting.g.dart';

/// What is approved. It has to name every unit that is missing or has to be put at the location,.
/// so that nothing is posted that the approver did not see.
@JsonSerializable()
class SerialCountPosting {
  const SerialCountPosting({
    required this.found,
    required this.missing,
  });
  
  factory SerialCountPosting.fromJson(Map<String, Object?> json) => _$SerialCountPostingFromJson(json);
  
  /// Every unit with the result `elsewhere`, `unlocated` or `scrapped`: they are put at the.
  /// location of the count.
  final List<String> found;

  /// Every unit with the result `missing`.
  final List<MissingUnit> missing;

  Map<String, Object?> toJson() => _$SerialCountPostingToJson(this);
}
