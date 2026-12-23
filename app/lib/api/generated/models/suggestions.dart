// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'busy_block.dart';

part 'suggestions.g.dart';

@JsonSerializable()
class Suggestions {
  const Suggestions({
    required this.slots,
  });
  
  factory Suggestions.fromJson(Map<String, Object?> json) => _$SuggestionsFromJson(json);
  
  /// Times when everybody and every resource asked for is free (and, unless `any_time`,.
  /// within the people's working hours), earliest first, starting on a quarter of an hour.
  final List<BusyBlock> slots;

  Map<String, Object?> toJson() => _$SuggestionsToJson(this);
}
