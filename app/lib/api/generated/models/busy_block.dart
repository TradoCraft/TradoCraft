// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'busy_block.g.dart';

@JsonSerializable()
class BusyBlock {
  const BusyBlock({
    required this.endsAt,
    required this.startsAt,
  });
  
  factory BusyBlock.fromJson(Map<String, Object?> json) => _$BusyBlockFromJson(json);
  
  @JsonKey(name: 'ends_at')
  final DateTime endsAt;
  @JsonKey(name: 'starts_at')
  final DateTime startsAt;

  Map<String, Object?> toJson() => _$BusyBlockToJson(this);
}
