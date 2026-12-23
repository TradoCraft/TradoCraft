// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'confirmed_line.g.dart';

@JsonSerializable()
class ConfirmedLine {
  const ConfirmedLine({
    required this.id,
    required this.lineIds,
  });
  
  factory ConfirmedLine.fromJson(Map<String, Object?> json) => _$ConfirmedLineFromJson(json);
  
  final String id;

  /// The open items of its proposal, of every part.
  @JsonKey(name: 'line_ids')
  final List<String> lineIds;

  Map<String, Object?> toJson() => _$ConfirmedLineToJson(this);
}
