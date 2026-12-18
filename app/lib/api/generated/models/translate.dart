// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'otherwise.dart';
import 'translate_entry.dart';

part 'translate.g.dart';

/// Replaces the value of a cell by another one.
@JsonSerializable()
class Translate {
  const Translate({
    required this.values,
    this.otherwise,
  });
  
  factory Translate.fromJson(Map<String, Object?> json) => _$TranslateFromJson(json);
  
  /// What happens to a non-empty cell that matches no entry; `keep` when absent.
  @JsonKey(includeIfNull: false)
  final Otherwise? otherwise;
  final List<TranslateEntry> values;

  Map<String, Object?> toJson() => _$TranslateToJson(this);
}
